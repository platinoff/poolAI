//! Event Sourcing for Distributed RAID
//!
//! This module provides event sourcing capabilities for auditability
//! and state reconstruction in the Distributed RAID system.

use crate::core::error::AppError;
use crate::core::time::{self, UtcTimestamp};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::fs::{File, OpenOptions};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::RwLock;
use tracing::info;
use uuid::Uuid;

/// Event types for Distributed RAID
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RaidEvent {
    /// Artifact was created
    ArtifactCreated {
        artifact_id: String,
        node_id: u64,
        #[serde(with = "crate::core::time::serde_rfc3339_z")]
        timestamp: UtcTimestamp,
        metadata: serde_json::Value,
    },
    /// Artifact was updated
    ArtifactUpdated {
        artifact_id: String,
        node_id: u64,
        #[serde(with = "crate::core::time::serde_rfc3339_z")]
        timestamp: UtcTimestamp,
        changes: serde_json::Value,
    },
    /// Artifact was deleted
    ArtifactDeleted {
        artifact_id: String,
        node_id: u64,
        #[serde(with = "crate::core::time::serde_rfc3339_z")]
        timestamp: UtcTimestamp,
    },
    /// Node joined the cluster
    NodeJoined {
        node_id: u64,
        address: String,
        #[serde(with = "crate::core::time::serde_rfc3339_z")]
        timestamp: UtcTimestamp,
    },
    /// Node left the cluster
    NodeLeft {
        node_id: u64,
        #[serde(with = "crate::core::time::serde_rfc3339_z")]
        timestamp: UtcTimestamp,
    },
    /// Replication started
    ReplicationStarted {
        artifact_id: String,
        source_node: u64,
        target_node: u64,
        #[serde(with = "crate::core::time::serde_rfc3339_z")]
        timestamp: UtcTimestamp,
    },
    /// Replication completed
    ReplicationCompleted {
        artifact_id: String,
        source_node: u64,
        target_node: u64,
        #[serde(with = "crate::core::time::serde_rfc3339_z")]
        timestamp: UtcTimestamp,
    },
}

/// Event with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventRecord {
    /// Unique event ID
    pub event_id: Uuid,
    /// Event sequence number
    pub sequence: u64,
    /// Event type and data
    pub event: RaidEvent,
    /// Event timestamp
    #[serde(with = "crate::core::time::serde_rfc3339_z")]
    pub timestamp: UtcTimestamp,
}

/// Snapshot data structure for fast recovery
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    /// Snapshot sequence (last event sequence included)
    pub sequence: u64,
    /// Snapshot timestamp
    #[serde(with = "crate::core::time::serde_rfc3339_z")]
    pub timestamp: UtcTimestamp,
    /// Artifact manifest snapshot
    pub artifacts: serde_json::Value,
    /// Nodes snapshot
    pub nodes: serde_json::Value,
}

/// Event store for Distributed RAID
pub struct EventStore {
    /// Storage path for events
    storage_path: PathBuf,
    /// Current sequence number
    sequence: Arc<RwLock<u64>>,
    /// Event log file path
    event_log_path: PathBuf,
    /// Snapshot file path
    snapshot_path: PathBuf,
}

impl EventStore {
    /// Create a new event store
    pub fn new(storage_path: PathBuf) -> Self {
        let event_log_path = storage_path.join("events.log");
        let snapshot_path = storage_path.join("snapshot.json");

        Self {
            storage_path,
            sequence: Arc::new(RwLock::new(0)),
            event_log_path,
            snapshot_path,
        }
    }

    /// Initialize the event store
    pub async fn initialize(&self) -> Result<(), AppError> {
        // Create storage directory if it doesn't exist
        tokio::fs::create_dir_all(&self.storage_path).await.map_err(|e| {
            AppError::ConfigError(format!(
                "Failed to create event store directory. Context: Cannot create directory for event store initialization. Suggestion: Check filesystem permissions and available disk space. Path: '{}', Error: {}",
                self.storage_path.display(),
                e
            ))
        })?;

        // Load existing events to determine current sequence
        let events = self.load_events().await?;
        let max_sequence = events.iter().map(|e| e.sequence).max().unwrap_or(0);

        *self.sequence.write().await = max_sequence;

        info!("Event store initialized with sequence: {}", max_sequence);
        Ok(())
    }

    /// Append an event to the store
    pub async fn append_event(&self, event: RaidEvent) -> Result<EventRecord, AppError> {
        let mut sequence = self.sequence.write().await;
        *sequence += 1;

        let event_record = EventRecord {
            event_id: Uuid::new_v4(),
            sequence: *sequence,
            event: event.clone(),
            timestamp: time::now(),
        };

        // Append to event log file
        self.append_to_log(&event_record).await?;

        info!(
            "Event appended: sequence={}, type={:?}",
            event_record.sequence,
            std::mem::discriminant(&event)
        );

        Ok(event_record)
    }

    /// Append multiple events in a batch (optimized for performance)
    ///
    /// This method is more efficient than calling `append_event` multiple times
    /// as it opens the file once and writes all events together.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use poolai::raid::events::{EventStore, RaidEvent};
    /// use poolai::core::time;
    /// use std::path::PathBuf;
    ///
    /// # async fn example() -> Result<(), poolai::core::error::AppError> {
    /// let store = EventStore::new(PathBuf::from("./events"));
    /// store.initialize().await?;
    ///
    /// let events = vec![
    ///     RaidEvent::ArtifactCreated {
    ///         artifact_id: "artifact-1".to_string(),
    ///         node_id: 1,
    ///         timestamp: time::now(),
    ///         metadata: serde_json::json!({}),
    ///     },
    ///     RaidEvent::ArtifactCreated {
    ///         artifact_id: "artifact-2".to_string(),
    ///         node_id: 1,
    ///         timestamp: time::now(),
    ///         metadata: serde_json::json!({}),
    ///     },
    /// ];
    ///
    /// let records = store.append_events_batch(events).await?;
    /// println!("Appended {} events", records.len());
    /// # Ok(())
    /// # }
    /// ```
    pub async fn append_events_batch(
        &self,
        events: Vec<RaidEvent>,
    ) -> Result<Vec<EventRecord>, AppError> {
        if events.is_empty() {
            return Ok(Vec::new());
        }

        let mut sequence = self.sequence.write().await;
        let mut event_records = Vec::with_capacity(events.len());

        // Create event records with sequential sequence numbers
        for event in events {
            *sequence += 1;
            event_records.push(EventRecord {
                event_id: Uuid::new_v4(),
                sequence: *sequence,
                event: event.clone(),
                timestamp: time::now(),
            });
        }

        // Append all events to log file in a single write operation (optimized)
        self.append_batch_to_log(&event_records).await?;

        info!(
            "Batch appended {} events: sequence range {}-{}",
            event_records.len(),
            event_records.first().map(|e| e.sequence).unwrap_or(0),
            event_records.last().map(|e| e.sequence).unwrap_or(0)
        );

        Ok(event_records)
    }

    /// Load all events from storage
    pub async fn load_events(&self) -> Result<Vec<EventRecord>, AppError> {
        if !self.event_log_path.exists() {
            return Ok(Vec::new());
        }

        let mut file = File::open(&self.event_log_path)
            .await
            .map_err(|e| AppError::ConfigError(format!(
                "Failed to open event log. Context: Cannot open event log file for reading. Suggestion: Verify file exists and has read permissions. Path: '{}', Error: {}",
                self.event_log_path.display(),
                e
            )))?;

        let mut contents = String::new();
        file.read_to_string(&mut contents)
            .await
            .map_err(|e| AppError::ConfigError(format!(
                "Failed to read event log. Context: Cannot read event log file contents. Suggestion: Check file permissions and disk I/O status. Path: '{}', Error: {}",
                self.event_log_path.display(),
                e
            )))?;

        // Parse events (one per line, JSON)
        let mut events = Vec::new();
        for line in contents.lines() {
            if line.trim().is_empty() {
                continue;
            }

            let event: EventRecord = serde_json::from_str(line)
                .map_err(|e| AppError::ConfigError(format!(
                    "Failed to parse event. Context: Cannot deserialize event record from JSON. Suggestion: Verify event log file integrity and JSON format. Line number: ~{}, Error: {}",
                    events.len() + 1,
                    e
                )))?;
            events.push(event);
        }

        Ok(events)
    }

    /// Get events since a specific sequence number
    pub async fn get_events_since(
        &self,
        since_sequence: u64,
    ) -> Result<Vec<EventRecord>, AppError> {
        let all_events = self.load_events().await?;
        Ok(all_events
            .into_iter()
            .filter(|e| e.sequence > since_sequence)
            .collect())
    }

    /// Get events for a specific artifact
    pub async fn get_events_for_artifact(
        &self,
        artifact_id: &str,
    ) -> Result<Vec<EventRecord>, AppError> {
        let all_events = self.load_events().await?;
        Ok(all_events
            .into_iter()
            .filter(|e| match &e.event {
                RaidEvent::ArtifactCreated {
                    artifact_id: id, ..
                } => id == artifact_id,
                RaidEvent::ArtifactUpdated {
                    artifact_id: id, ..
                } => id == artifact_id,
                RaidEvent::ArtifactDeleted {
                    artifact_id: id, ..
                } => id == artifact_id,
                RaidEvent::ReplicationStarted {
                    artifact_id: id, ..
                } => id == artifact_id,
                RaidEvent::ReplicationCompleted {
                    artifact_id: id, ..
                } => id == artifact_id,
                _ => false,
            })
            .collect())
    }

    /// Get current sequence number
    pub async fn get_current_sequence(&self) -> u64 {
        *self.sequence.read().await
    }

    /// Append event to log file
    async fn append_to_log(&self, event: &EventRecord) -> Result<(), AppError> {
        let json = serde_json::to_string(event)
            .map_err(|e| AppError::ConfigError(format!(
                "Failed to serialize event. Context: Cannot serialize event record to JSON. Suggestion: Verify event data structure and serialization logic. Event sequence: {}, Error: {}",
                event.sequence,
                e
            )))?;

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.event_log_path)
            .await
            .map_err(|e| {
                AppError::ConfigError(format!(
                    "Failed to open event log for writing. Context: Cannot open event log file for appending. Suggestion: Check filesystem permissions and available disk space. Path: '{}', Error: {}",
                    self.event_log_path.display(),
                    e
                ))
            })?;

        file.write_all(json.as_bytes())
            .await
            .map_err(|e| AppError::ConfigError(format!(
                "Failed to write event. Context: Cannot write event data to log file. Suggestion: Check disk space and I/O status. Event sequence: {}, Path: '{}', Error: {}",
                event.sequence,
                self.event_log_path.display(),
                e
            )))?;

        file.write_all(b"\n")
            .await
            .map_err(|e| AppError::ConfigError(format!(
                "Failed to write newline. Context: Cannot write newline separator to event log. Suggestion: Check disk space and I/O status. Path: '{}', Error: {}",
                self.event_log_path.display(),
                e
            )))?;

        file.sync_all()
            .await
            .map_err(|e| AppError::ConfigError(format!(
                "Failed to sync event log. Context: Cannot sync event log to disk. Suggestion: Check disk I/O status and filesystem health. Path: '{}', Error: {}",
                self.event_log_path.display(),
                e
            )))?;

        Ok(())
    }

    /// Append multiple events to log file in a single write operation (optimized)
    async fn append_batch_to_log(&self, events: &[EventRecord]) -> Result<(), AppError> {
        if events.is_empty() {
            return Ok(());
        }

        // Pre-allocate buffer for better performance
        let mut buffer = String::with_capacity(events.len() * 256); // Estimate 256 bytes per event

        // Serialize all events to buffer
        for event in events {
            let json = serde_json::to_string(event)
                .map_err(|e| AppError::ConfigError(format!(
                    "Failed to serialize event. Context: Cannot serialize event record to JSON. Suggestion: Verify event data structure and serialization logic. Event sequence: {}, Error: {}",
                    event.sequence,
                    e
                )))?;
            buffer.push_str(&json);
            buffer.push('\n');
        }

        // Write all events in a single I/O operation (optimized)
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.event_log_path)
            .await
            .map_err(|e| {
                AppError::ConfigError(format!(
                    "Failed to open event log for batch writing. Context: Cannot open event log file for appending. Suggestion: Check filesystem permissions and available disk space. Path: '{}', Error: {}",
                    self.event_log_path.display(),
                    e
                ))
            })?;

        file.write_all(buffer.as_bytes())
            .await
            .map_err(|e| AppError::ConfigError(format!(
                "Failed to write batch events. Context: Cannot write event batch data to log file. Suggestion: Check disk space and I/O status. Batch size: {}, Path: '{}', Error: {}",
                events.len(),
                self.event_log_path.display(),
                e
            )))?;

        file.sync_all()
            .await
            .map_err(|e| AppError::ConfigError(format!(
                "Failed to sync event log batch. Context: Cannot sync event log to disk. Suggestion: Check disk I/O status and filesystem health. Path: '{}', Error: {}",
                self.event_log_path.display(),
                e
            )))?;

        Ok(())
    }

    /// Get event log path
    pub fn event_log_path(&self) -> &PathBuf {
        &self.event_log_path
    }

    /// Get snapshot path
    pub fn snapshot_path(&self) -> &PathBuf {
        &self.snapshot_path
    }

    /// Replay events to reconstruct state
    ///
    /// This method replays all events from the store, allowing
    /// state reconstruction from the event log.
    pub async fn replay_events<F>(&self, mut handler: F) -> Result<(), AppError>
    where
        F: FnMut(&EventRecord) -> Result<(), AppError>,
    {
        let events = self.load_events().await?;

        for event in events {
            handler(&event)?;
        }

        Ok(())
    }

    /// Get events in a time range
    pub async fn get_events_in_range(
        &self,
        start: UtcTimestamp,
        end: UtcTimestamp,
    ) -> Result<Vec<EventRecord>, AppError> {
        let all_events = self.load_events().await?;
        Ok(all_events
            .into_iter()
            .filter(|e| e.timestamp >= start && e.timestamp <= end)
            .collect())
    }

    /// Create a snapshot of current state
    ///
    /// This creates a snapshot that can be used for fast recovery
    /// without replaying all events from the beginning.
    pub async fn create_snapshot(
        &self,
        artifacts: &crate::raid::manifest::ArtifactManifest,
        nodes: &[crate::raid::RaidNode],
    ) -> Result<Snapshot, AppError> {
        let sequence = self.get_current_sequence().await;
        let timestamp = time::now();

        let artifacts_json = serde_json::to_value(artifacts)
            .map_err(|e| AppError::ConfigError(format!(
                "Failed to serialize artifacts. Context: Cannot serialize artifact manifest to JSON for snapshot. Suggestion: Verify artifact manifest structure and serialization logic. Snapshot sequence: {}, Error: {}",
                sequence,
                e
            )))?;

        let nodes_json = serde_json::to_value(nodes)
            .map_err(|e| AppError::ConfigError(format!(
                "Failed to serialize nodes. Context: Cannot serialize node list to JSON for snapshot. Suggestion: Verify node list structure and serialization logic. Snapshot sequence: {}, Error: {}",
                sequence,
                e
            )))?;

        let snapshot = Snapshot {
            sequence,
            timestamp,
            artifacts: artifacts_json,
            nodes: nodes_json,
        };

        // Save snapshot to file
        let snapshot_json = serde_json::to_string_pretty(&snapshot)
            .map_err(|e| AppError::ConfigError(format!(
                "Failed to serialize snapshot. Context: Cannot serialize snapshot data to JSON. Suggestion: Verify snapshot structure and serialization logic. Snapshot sequence: {}, Error: {}",
                sequence,
                e
            )))?;

        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&self.snapshot_path)
            .await
            .map_err(|e| AppError::ConfigError(format!(
                "Failed to open snapshot file. Context: Cannot open snapshot file for writing. Suggestion: Check filesystem permissions and available disk space. Path: '{}', Error: {}",
                self.snapshot_path.display(),
                e
            )))?;

        file.write_all(snapshot_json.as_bytes())
            .await
            .map_err(|e| AppError::ConfigError(format!(
                "Failed to write snapshot. Context: Cannot write snapshot data to file. Suggestion: Check disk space and I/O status. Snapshot sequence: {}, Path: '{}', Error: {}",
                sequence,
                self.snapshot_path.display(),
                e
            )))?;

        file.sync_all()
            .await
            .map_err(|e| AppError::ConfigError(format!(
                "Failed to sync snapshot. Context: Cannot sync snapshot file to disk. Suggestion: Check disk I/O status and filesystem health. Path: '{}', Error: {}",
                self.snapshot_path.display(),
                e
            )))?;

        info!(
            "Snapshot created: sequence={}, timestamp={}",
            sequence, timestamp
        );
        Ok(snapshot)
    }

    /// Load snapshot from storage
    pub async fn load_snapshot(&self) -> Result<Option<Snapshot>, AppError> {
        if !self.snapshot_path.exists() {
            return Ok(None);
        }

        let mut file = File::open(&self.snapshot_path)
            .await
            .map_err(|e| AppError::ConfigError(format!(
                "Failed to open snapshot file. Context: Cannot open snapshot file for reading. Suggestion: Verify file exists and has read permissions. Path: '{}', Error: {}",
                self.snapshot_path.display(),
                e
            )))?;

        let mut contents = String::new();
        file.read_to_string(&mut contents)
            .await
            .map_err(|e| AppError::ConfigError(format!(
                "Failed to read snapshot. Context: Cannot read snapshot file contents. Suggestion: Check file permissions and disk I/O status. Path: '{}', Error: {}",
                self.snapshot_path.display(),
                e
            )))?;

        let snapshot: Snapshot = serde_json::from_str(&contents)
            .map_err(|e| AppError::ConfigError(format!(
                "Failed to parse snapshot. Context: Cannot deserialize snapshot from JSON. Suggestion: Verify snapshot file integrity and JSON format. Path: '{}', Error: {}",
                self.snapshot_path.display(),
                e
            )))?;

        Ok(Some(snapshot))
    }

    /// Replay events since snapshot
    ///
    /// This method loads a snapshot and replays only events that occurred
    /// after the snapshot, allowing for fast state reconstruction.
    pub async fn replay_events_since_snapshot<F>(&self, mut handler: F) -> Result<u64, AppError>
    where
        F: FnMut(&EventRecord) -> Result<(), AppError>,
    {
        // Try to load snapshot
        let snapshot = self.load_snapshot().await?;
        let start_sequence = snapshot.as_ref().map(|s| s.sequence).unwrap_or(0);

        // Replay events since snapshot
        let events = self.get_events_since(start_sequence).await?;
        for event in events {
            handler(&event)?;
        }

        Ok(start_sequence)
    }
}
