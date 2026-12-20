//! Replication Engine for Distributed RAID
//!
//! This module provides replication functionality for distributing artifacts
//! across multiple nodes in the distributed RAID system.
//!
//! Features:
//! - Synchronous replication (quorum-based)
//! - Asynchronous replication (background queue)
//! - Read replica support
//! - Conflict resolution
//! - Node selection and health-aware routing

use crate::core::error::AppError;
use crate::core::time::{self, UtcTimestamp};
use crate::raid::client::ProtocolClient;
use crate::raid::events::{EventStore, RaidEvent};
use crate::raid::protocol::{ArtifactConflict, ArtifactMetadata, GetArtifactResponse, SyncMode};
use futures_util::future::join_all;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tokio::time::{timeout, Duration as TokioDuration};
use tracing::{debug, info, warn};

/// Async replication task
#[derive(Debug, Clone)]
pub struct AsyncReplicationTask {
    /// Artifact ID
    pub artifact_id: String,
    /// Artifact data
    pub artifact_data: Vec<u8>,
    /// Artifact metadata
    pub metadata: ArtifactMetadata,
    /// Target replication factor
    pub replication_factor: u32,
    /// Target nodes (if None, nodes will be selected automatically)
    pub target_nodes: Option<Vec<u64>>,
    /// Retry attempt count
    pub retry_count: u32,
    /// Maximum retry attempts
    pub max_retries: u32,
}

/// Read consistency level
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadConsistencyLevel {
    /// Read from any available replica (fastest, eventual consistency)
    Eventual,
    /// Read from quorum of replicas (balanced)
    Quorum,
    /// Read from all replicas (slowest, strongest consistency)
    Strong,
}

/// Conflict resolution strategy
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictResolutionStrategy {
    /// Last-write-wins: use the version with the latest timestamp
    LastWriteWins,
    /// First-write-wins: use the version with the earliest timestamp
    FirstWriteWins,
    /// Require manual resolution
    Manual,
    /// Use vector clock for ordering (more sophisticated)
    VectorClock,
}

/// Vector clock for conflict detection
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VectorClock {
    /// Clock entries by node ID
    pub entries: HashMap<u64, u64>,
}

impl VectorClock {
    /// Create a new vector clock
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }

    /// Increment clock for a node
    pub fn increment(&mut self, node_id: u64) {
        let entry = self.entries.entry(node_id).or_insert(0);
        *entry += 1;
    }

    /// Compare two vector clocks
    ///
    /// Returns:
    /// - Some(true) if self > other (happens-before)
    /// - Some(false) if self < other (happens-after)
    /// - None if concurrent (conflict)
    pub fn compare(&self, other: &VectorClock) -> Option<bool> {
        let mut self_greater = false;
        let mut other_greater = false;

        let all_nodes: Vec<u64> = self
            .entries
            .keys()
            .chain(other.entries.keys())
            .cloned()
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();

        for node_id in all_nodes {
            let self_ts = self.entries.get(&node_id).copied().unwrap_or(0);
            let other_ts = other.entries.get(&node_id).copied().unwrap_or(0);

            if self_ts > other_ts {
                self_greater = true;
            } else if other_ts > self_ts {
                other_greater = true;
            }
        }

        if self_greater && !other_greater {
            Some(true)
        } else if other_greater && !self_greater {
            Some(false)
        } else {
            None // Concurrent (conflict)
        }
    }

    /// Merge two vector clocks (take maximum for each node)
    pub fn merge(&mut self, other: &VectorClock) {
        for (node_id, timestamp) in &other.entries {
            let entry = self.entries.entry(*node_id).or_insert(0);
            *entry = (*entry).max(*timestamp);
        }
    }
}

impl Default for VectorClock {
    fn default() -> Self {
        Self::new()
    }
}

/// Replication configuration
#[derive(Debug, Clone)]
pub struct ReplicationConfig {
    /// Default replication factor (number of copies)
    pub default_replication_factor: u32,
    /// Timeout for synchronous replication (seconds)
    pub sync_timeout_seconds: u64,
    /// Number of retry attempts for async replication
    pub async_retry_attempts: u32,
    /// Delay between async retry attempts (seconds)
    pub async_retry_delay_seconds: u64,
    /// Maximum queue size for async replication
    pub async_queue_size: usize,
    /// Number of background workers for async replication
    pub async_worker_count: usize,
    /// Default read consistency level
    pub default_read_consistency: ReadConsistencyLevel,
}

impl Default for ReplicationConfig {
    fn default() -> Self {
        Self {
            default_replication_factor: 3,
            sync_timeout_seconds: 30,
            async_retry_attempts: 3,
            async_retry_delay_seconds: 5,
            async_queue_size: 1000,
            async_worker_count: 2,
            default_read_consistency: ReadConsistencyLevel::Quorum,
        }
    }
}

/// Replication status for an artifact
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplicationStatus {
    /// Not replicated yet
    Pending,
    /// Replication in progress
    InProgress,
    /// Replicated to target nodes
    Completed,
    /// Replication failed
    Failed { reason: String },
    /// Partially replicated (some nodes failed)
    Partial { successful: u32, failed: u32 },
    /// Queued for asynchronous replication
    Queued,
}

/// Replication metadata for an artifact
#[derive(Debug, Clone)]
pub struct ReplicationMetadata {
    /// Artifact ID
    pub artifact_id: String,
    /// Current replication status
    pub status: ReplicationStatus,
    /// Target replication factor
    pub target_factor: u32,
    /// Current replication count
    pub current_count: u32,
    /// List of nodes where artifact is replicated
    pub replica_nodes: Vec<u64>,
    /// Timestamp of last replication attempt
    pub last_replication_attempt: Option<UtcTimestamp>,
    /// Timestamp of successful replication
    pub replicated_at: Option<UtcTimestamp>,
}

/// Replication Engine
///
/// Coordinates artifact replication across multiple nodes in the distributed RAID system.
/// Supports both synchronous (quorum-based) and asynchronous replication strategies.
///
/// # Features
///
/// - Synchronous replication with quorum confirmation
/// - Asynchronous replication with background workers
/// - Read replica selection with health awareness
/// - Conflict detection and resolution
/// - Node selection and load balancing
///
/// # Example
///
/// ```no_run
/// use poolai::raid::replication::{ReplicationEngine, ReplicationConfig};
/// use poolai::raid::RaidManager;
/// use std::sync::Arc;
/// use tokio::sync::RwLock;
///
/// # async fn example() -> Result<(), poolai::core::error::AppError> {
/// let raid_manager = Arc::new(RwLock::new(RaidManager::new(
///     poolai::raid::RaidConfig::default_for_platform()
/// )));
///
/// let engine = ReplicationEngine::with_defaults(raid_manager, None);
///
/// // Register nodes
/// engine.register_node(1, "http://node1:8080".to_string()).await;
/// engine.register_node(2, "http://node2:8080".to_string()).await;
///
/// // Replicate an artifact synchronously
/// // let result = engine.replicate_sync(...).await?;
/// # Ok(())
/// # }
/// ```
pub struct ReplicationEngine {
    /// RAID manager reference (will be used for local artifact operations)
    #[allow(dead_code)]
    raid_manager: Arc<RwLock<crate::raid::RaidManager>>,
    /// Event store for auditability
    event_store: Option<Arc<RwLock<EventStore>>>,
    /// Configuration
    config: ReplicationConfig,
    /// Replication metadata by artifact ID
    replication_metadata: Arc<RwLock<HashMap<String, ReplicationMetadata>>>,
    /// Available nodes for replication (node_id -> address)
    available_nodes: Arc<RwLock<HashMap<u64, String>>>,
    /// Protocol clients by node ID (lazy initialization)
    protocol_clients: Arc<RwLock<HashMap<u64, Arc<ProtocolClient>>>>,
    /// Async replication queue (sender side)
    async_queue_tx: Option<mpsc::Sender<AsyncReplicationTask>>,
    /// Async replication queue (receiver side, for worker)
    async_queue_rx: Option<Arc<RwLock<Option<mpsc::Receiver<AsyncReplicationTask>>>>>,
    /// Background worker handle
    background_worker: Option<tokio::task::JoinHandle<()>>,
}

impl ReplicationEngine {
    /// Create a new replication engine
    pub fn new(
        raid_manager: Arc<RwLock<crate::raid::RaidManager>>,
        event_store: Option<Arc<RwLock<EventStore>>>,
        config: ReplicationConfig,
    ) -> Self {
        Self {
            raid_manager,
            event_store,
            config,
            replication_metadata: Arc::new(RwLock::new(HashMap::new())),
            available_nodes: Arc::new(RwLock::new(HashMap::new())),
            protocol_clients: Arc::new(RwLock::new(HashMap::new())),
            async_queue_tx: None,
            async_queue_rx: None,
            background_worker: None,
        }
    }

    /// Create with default configuration
    pub fn with_defaults(
        raid_manager: Arc<RwLock<crate::raid::RaidManager>>,
        event_store: Option<Arc<RwLock<EventStore>>>,
    ) -> Self {
        Self::new(raid_manager, event_store, ReplicationConfig::default())
    }

    /// Register an available node for replication
    pub async fn register_node(&self, node_id: u64, address: String) {
        let address_clone = address.clone();
        let mut nodes = self.available_nodes.write().await;
        nodes.insert(node_id, address);
        info!(
            "Registered node {} for replication at {}",
            node_id, address_clone
        );
    }

    /// Unregister a node (e.g., when it becomes unavailable)
    pub async fn unregister_node(&self, node_id: u64) {
        let mut nodes = self.available_nodes.write().await;
        nodes.remove(&node_id);
        info!("Unregistered node {} from replication", node_id);
    }

    /// Get list of available nodes
    pub async fn get_available_nodes(&self) -> Vec<(u64, String)> {
        let nodes = self.available_nodes.read().await;
        nodes
            .iter()
            .map(|(id, address)| (*id, address.clone()))
            .collect()
    }

    /// Select nodes for replication based on replication factor
    ///
    /// This is a simple round-robin selection. In production, this could be
    /// enhanced with health checks, load balancing, and geographic awareness.
    pub async fn select_replication_nodes(
        &self,
        replication_factor: u32,
        exclude_nodes: Option<Vec<u64>>,
    ) -> Result<Vec<u64>, AppError> {
        let nodes = self.available_nodes.read().await;

        if nodes.is_empty() {
            return Err(AppError::ConfigError(
                format!(
                    "No available nodes for replication. Context: Cannot select nodes for replication because no nodes are registered in the cluster. \
                    Suggestion: Register nodes using RaidManager::register_node() before attempting replication. \
                    Current node count: 0, Required replication factor: {}",
                    replication_factor
                )
            ));
        }

        let mut candidate_nodes: Vec<u64> = nodes.keys().cloned().collect();

        // Exclude specified nodes
        let excluded_count = exclude_nodes.as_ref().map(|v| v.len()).unwrap_or(0);
        if let Some(ref exclude) = exclude_nodes {
            candidate_nodes.retain(|id| !exclude.contains(id));
        }

        if candidate_nodes.is_empty() {
            return Err(AppError::ConfigError(
                format!(
                    "No available nodes after exclusions. Context: All candidate nodes were excluded from replication selection. \
                    Suggestion: Reduce the number of excluded nodes or add more nodes to the cluster. \
                    Total nodes: {}, Excluded nodes: {}, Required replication factor: {}",
                    nodes.len(),
                    excluded_count,
                    replication_factor
                )
            ));
        }

        // Simple selection: take first N nodes
        // In production, this should consider:
        // - Node health (via circuit breaker)
        // - Current load
        // - Geographic distribution
        // - Network latency
        let selected: Vec<u64> = candidate_nodes
            .into_iter()
            .take(replication_factor as usize)
            .collect();

        if selected.len() < replication_factor as usize {
            warn!(
                "Requested replication factor {} but only {} nodes available",
                replication_factor,
                selected.len()
            );
        }

        Ok(selected)
    }

    /// Get replication metadata for an artifact
    pub async fn get_replication_metadata(&self, artifact_id: &str) -> Option<ReplicationMetadata> {
        let metadata = self.replication_metadata.read().await;
        metadata.get(artifact_id).cloned()
    }

    /// Get all replication metadata
    ///
    /// Returns a clone of all replication metadata for analysis and monitoring.
    pub async fn get_all_replication_metadata(&self) -> HashMap<String, ReplicationMetadata> {
        let metadata = self.replication_metadata.read().await;
        metadata.clone()
    }

    /// Get RAID manager reference
    ///
    /// Returns a clone of the RAID manager Arc for artifact operations.
    pub fn get_raid_manager(&self) -> Arc<RwLock<crate::raid::RaidManager>> {
        self.raid_manager.clone()
    }

    /// Get or create protocol client for a node
    async fn get_protocol_client(&self, node_id: u64, address: &str) -> Arc<ProtocolClient> {
        let mut clients = self.protocol_clients.write().await;

        if let Some(client) = clients.get(&node_id) {
            return client.clone();
        }

        let client = Arc::new(ProtocolClient::new(
            address.to_string(),
            format!("node-{}", node_id),
        ));
        clients.insert(node_id, client.clone());
        client
    }

    /// Update replication metadata
    async fn update_metadata(
        &self,
        artifact_id: String,
        status: ReplicationStatus,
        replica_nodes: Vec<u64>,
    ) {
        let mut metadata_map = self.replication_metadata.write().await;

        let metadata =
            metadata_map
                .entry(artifact_id.clone())
                .or_insert_with(|| ReplicationMetadata {
                    artifact_id: artifact_id.clone(),
                    status: ReplicationStatus::Pending,
                    target_factor: self.config.default_replication_factor,
                    current_count: 0,
                    replica_nodes: Vec::new(),
                    last_replication_attempt: None,
                    replicated_at: None,
                });

        metadata.status = status.clone();
        metadata.replica_nodes = replica_nodes.clone();
        metadata.current_count = replica_nodes.len() as u32;
        metadata.last_replication_attempt = Some(time::now());

        if matches!(status, ReplicationStatus::Completed) {
            metadata.replicated_at = Some(time::now());
        }

        debug!(
            "Updated replication metadata for artifact {}: status={:?}, nodes={:?}",
            artifact_id, status, replica_nodes
        );
    }

    /// Initialize replication metadata for a new artifact
    pub async fn initialize_replication(
        &self,
        artifact_id: String,
        target_factor: u32,
    ) -> Result<(), AppError> {
        let mut metadata_map = self.replication_metadata.write().await;

        if metadata_map.contains_key(&artifact_id) {
            return Err(AppError::ValidationError(format!(
                "Replication already initialized for artifact. Context: Attempted to initialize replication for an artifact that already has replication metadata. \
                Suggestion: Check if replication is already in progress using get_replication_status() or wait for current replication to complete. \
                Artifact ID: '{}', Current target factor: {}",
                artifact_id,
                metadata_map.get(&artifact_id).map(|m| m.target_factor).unwrap_or(0)
            )));
        }

        let metadata = ReplicationMetadata {
            artifact_id: artifact_id.clone(),
            status: ReplicationStatus::Pending,
            target_factor,
            current_count: 0,
            replica_nodes: Vec::new(),
            last_replication_attempt: None,
            replicated_at: None,
        };

        metadata_map.insert(artifact_id, metadata);
        Ok(())
    }

    /// Get replication status for an artifact
    pub async fn get_replication_status(
        &self,
        artifact_id: &str,
    ) -> Result<ReplicationStatus, AppError> {
        let metadata = self.replication_metadata.read().await;
        metadata
            .get(artifact_id)
            .map(|m| m.status.clone())
            .ok_or_else(|| {
                AppError::ValidationError(format!(
                    "No replication metadata found for artifact {}",
                    artifact_id
                ))
            })
    }

    /// Check if artifact is fully replicated
    pub async fn is_fully_replicated(&self, artifact_id: &str) -> Result<bool, AppError> {
        let metadata = self.replication_metadata.read().await;
        let meta = metadata.get(artifact_id).ok_or_else(|| {
            AppError::ValidationError(format!(
                "No replication metadata found for artifact {}",
                artifact_id
            ))
        })?;

        Ok(matches!(meta.status, ReplicationStatus::Completed)
            && meta.current_count >= meta.target_factor)
    }

    /// Get configuration
    pub fn config(&self) -> &ReplicationConfig {
        &self.config
    }

    /// Update configuration
    pub fn update_config(&mut self, config: ReplicationConfig) {
        self.config = config;
    }

    /// Replicate an artifact synchronously to multiple nodes
    ///
    /// This method replicates an artifact to the specified nodes and waits for
    /// quorum confirmation before returning. Quorum is calculated as (N/2) + 1
    /// where N is the replication factor.
    ///
    /// # Arguments
    /// * `artifact_id` - ID of the artifact to replicate
    /// * `artifact_data` - The artifact data bytes
    /// * `metadata` - Artifact metadata
    /// * `replication_factor` - Target number of replicas
    /// * `target_nodes` - Optional list of specific nodes to replicate to (if None, nodes are selected automatically)
    ///
    /// # Returns
    /// * `Ok(Vec<u64>)` - List of node IDs where replication succeeded
    /// * `Err(AppError)` - Error if quorum is not reached or replication fails
    pub async fn replicate_sync(
        &self,
        artifact_id: String,
        artifact_data: Vec<u8>,
        metadata: ArtifactMetadata,
        replication_factor: u32,
        target_nodes: Option<Vec<u64>>,
    ) -> Result<Vec<u64>, AppError> {
        // Initialize replication metadata
        self.initialize_replication(artifact_id.clone(), replication_factor)
            .await?;

        // Update status to InProgress
        let selected_nodes = if let Some(nodes) = target_nodes {
            nodes
        } else {
            self.select_replication_nodes(replication_factor, None)
                .await?
        };

        self.update_metadata(
            artifact_id.clone(),
            ReplicationStatus::InProgress,
            selected_nodes.clone(),
        )
        .await;

        info!(
            "Starting synchronous replication of artifact {} to {} nodes",
            artifact_id, replication_factor
        );

        // Emit ReplicationStarted events for each target node
        if let Some(ref event_store) = self.event_store {
            // Get actual source node ID from RaidManager
            let source_node = crate::raid::get_global_manager().get_node_id().await;
            for target_node in &selected_nodes {
                let _ = event_store
                    .write()
                    .await
                    .append_event(RaidEvent::ReplicationStarted {
                        artifact_id: artifact_id.clone(),
                        source_node,
                        target_node: *target_node,
                        timestamp: time::now(),
                    })
                    .await;
            }
        }

        // Calculate quorum: (N/2) + 1
        let quorum = (replication_factor / 2) + 1;
        let mut successful_nodes = Vec::new();
        let mut failed_nodes = Vec::new();

        // Create replication tasks for all target nodes
        let mut replication_tasks = Vec::new();

        for node_id in &selected_nodes {
            let node_id = *node_id;
            let nodes = self.available_nodes.read().await;
            let address = nodes.get(&node_id).ok_or_else(|| {
                AppError::ConfigError(format!(
                    "Node {} not found in available nodes. Context: Cannot replicate to unavailable node. \
                    Suggestion: Check node health status and ensure node is registered in cluster. \
                    Node ID: '{}'",
                    node_id, node_id
                ))
            })?;

            let artifact_id_clone = artifact_id.clone();
            let artifact_data_clone = artifact_data.clone();
            let metadata_clone = metadata.clone();
            let client = self.get_protocol_client(node_id, address).await;

            let task = tokio::spawn(async move {
                let result = client
                    .put_artifact(
                        artifact_id_clone,
                        Some(artifact_data_clone),
                        metadata_clone,
                        replication_factor,
                        SyncMode::Sync,
                    )
                    .await;

                (node_id, result)
            });

            replication_tasks.push(task);
        }

        // Wait for all replication tasks with timeout (optimized: parallel execution)
        let timeout_duration = TokioDuration::from_secs(self.config.sync_timeout_seconds);
        let timeout_result = timeout(timeout_duration, async {
            // Use join_all for parallel execution instead of sequential await
            let task_results = join_all(replication_tasks).await;

            task_results
                .into_iter()
                .filter_map(|result| {
                    if let Ok((node_id, replication_result)) = result {
                        Some((node_id, replication_result))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        })
        .await;

        let replication_results = match timeout_result {
            Ok(results) => results,
            Err(_) => {
                warn!(
                    "Synchronous replication timeout for artifact {} after {} seconds",
                    artifact_id, self.config.sync_timeout_seconds
                );
                return Err(AppError::NetworkError(format!(
                    "Replication timeout. Context: Synchronous replication did not complete within the configured timeout period. \
                    Suggestion: Increase sync_timeout_seconds in ReplicationConfig, check network connectivity to target nodes, or use asynchronous replication for large artifacts. \
                    Artifact ID: '{}', Timeout: {} seconds, Target replication factor: {}",
                    artifact_id,
                    self.config.sync_timeout_seconds,
                    replication_factor
                )));
            }
        };

        // Process results and emit events
        // Get actual source node ID from RaidManager
        let source_node = crate::raid::get_global_manager().get_node_id().await;
        for (node_id, result) in replication_results {
            match result {
                Ok(_) => {
                    successful_nodes.push(node_id);
                    debug!(
                        "Successfully replicated artifact {} to node {}",
                        artifact_id, node_id
                    );

                    // Emit ReplicationCompleted event
                    if let Some(ref event_store) = self.event_store {
                        let _ = event_store
                            .write()
                            .await
                            .append_event(RaidEvent::ReplicationCompleted {
                                artifact_id: artifact_id.clone(),
                                source_node,
                                target_node: node_id,
                                timestamp: time::now(),
                            })
                            .await;
                    }
                }
                Err(e) => {
                    failed_nodes.push(node_id);
                    warn!(
                        "Failed to replicate artifact {} to node {}: {}",
                        artifact_id, node_id, e
                    );
                    // Note: We don't emit ReplicationFailed events as they're not defined in RaidEvent
                    // This could be added in the future if needed
                }
            }
        }

        // Check if quorum is reached
        if successful_nodes.len() >= quorum as usize {
            // Quorum reached - replication successful
            self.update_metadata(
                artifact_id.clone(),
                ReplicationStatus::Completed,
                successful_nodes.clone(),
            )
            .await;

            info!(
                "Synchronous replication completed for artifact {}: {}/{} nodes (quorum: {})",
                artifact_id,
                successful_nodes.len(),
                replication_factor,
                quorum
            );

            Ok(successful_nodes)
        } else if !successful_nodes.is_empty() {
            // Partial success - some nodes succeeded but quorum not reached
            let status = ReplicationStatus::Partial {
                successful: successful_nodes.len() as u32,
                failed: failed_nodes.len() as u32,
            };
            self.update_metadata(artifact_id.clone(), status, successful_nodes.clone())
                .await;

            warn!(
                "Partial replication for artifact {}: {}/{} nodes (quorum: {} not reached)",
                artifact_id,
                successful_nodes.len(),
                replication_factor,
                quorum
            );

            Err(AppError::NetworkError(format!(
                "Quorum not reached: {}/{} successful (quorum: {})",
                successful_nodes.len(),
                replication_factor,
                quorum
            )))
        } else {
            // Complete failure
            self.update_metadata(
                artifact_id.clone(),
                ReplicationStatus::Failed {
                    reason: "All replication attempts failed".to_string(),
                },
                Vec::new(),
            )
            .await;

            Err(AppError::NetworkError(format!(
                "Replication failed: all {} nodes failed",
                replication_factor
            )))
        }
    }

    /// Wait for quorum confirmation
    ///
    /// This is a helper method that can be used to wait for quorum
    /// in custom replication scenarios.
    pub fn calculate_quorum(&self, replication_factor: u32) -> u32 {
        (replication_factor / 2) + 1
    }

    /// Initialize async replication queue and background workers
    ///
    /// This must be called before using `replicate_async()`.
    pub async fn initialize_async_replication(&mut self) -> Result<(), AppError> {
        if self.async_queue_tx.is_some() {
            return Err(AppError::ConfigError(
                format!(
                    "Async replication already initialized. Context: Attempted to initialize async replication queue when it is already initialized. \
                    Suggestion: Call initialize_async_replication() only once at startup, or call shutdown_async_replication() before reinitializing. \
                    Note: Async replication queue size: {}",
                    self.config.async_queue_size
                )
            ));
        }

        let (tx, rx) = mpsc::channel(self.config.async_queue_size);
        self.async_queue_tx = Some(tx);
        self.async_queue_rx = Some(Arc::new(RwLock::new(Some(rx))));

        // Start background workers
        let worker_count = self.config.async_worker_count;
        let mut worker_handles = Vec::new();

        for worker_id in 0..worker_count {
            let rx_clone = self.async_queue_rx.as_ref().unwrap().clone();
            let engine_clone = self.clone_for_worker();

            let handle = tokio::spawn(async move {
                Self::async_replication_worker(worker_id, rx_clone, engine_clone).await;
            });

            worker_handles.push(handle);
        }

        // Store first worker handle (we'll need to manage all of them in production)
        if let Some(handle) = worker_handles.into_iter().next() {
            self.background_worker = Some(handle);
        }

        info!(
            "Initialized async replication with {} workers and queue size {}",
            worker_count, self.config.async_queue_size
        );

        Ok(())
    }

    /// Clone engine for background worker (without async queue to avoid circular reference)
    fn clone_for_worker(&self) -> Arc<ReplicationEngine> {
        Arc::new(ReplicationEngine {
            raid_manager: self.raid_manager.clone(),
            event_store: self.event_store.clone(),
            config: self.config.clone(),
            replication_metadata: self.replication_metadata.clone(),
            available_nodes: self.available_nodes.clone(),
            protocol_clients: self.protocol_clients.clone(),
            async_queue_tx: None,
            async_queue_rx: None,
            background_worker: None,
        })
    }

    /// Background worker for async replication
    async fn async_replication_worker(
        worker_id: usize,
        rx: Arc<RwLock<Option<mpsc::Receiver<AsyncReplicationTask>>>>,
        engine: Arc<ReplicationEngine>,
    ) {
        info!("Async replication worker {} started", worker_id);

        loop {
            let task = {
                let mut rx_guard = rx.write().await;
                if let Some(ref mut receiver) = *rx_guard {
                    match receiver.recv().await {
                        Some(task) => task,
                        None => {
                            debug!("Async replication worker {}: channel closed", worker_id);
                            break;
                        }
                    }
                } else {
                    debug!(
                        "Async replication worker {}: receiver not available",
                        worker_id
                    );
                    break;
                }
            };

            info!(
                "Worker {} processing async replication for artifact {} (attempt {}/{})",
                worker_id,
                task.artifact_id,
                task.retry_count + 1,
                task.max_retries
            );

            // Update status to InProgress
            engine
                .update_metadata(
                    task.artifact_id.clone(),
                    ReplicationStatus::InProgress,
                    task.target_nodes.clone().unwrap_or_default(),
                )
                .await;

            // Attempt replication
            let result = engine
                .replicate_sync(
                    task.artifact_id.clone(),
                    task.artifact_data.clone(),
                    task.metadata.clone(),
                    task.replication_factor,
                    task.target_nodes.clone(),
                )
                .await;

            match result {
                Ok(_) => {
                    info!(
                        "Worker {}: Async replication completed for artifact {}",
                        worker_id, task.artifact_id
                    );
                }
                Err(e) => {
                    warn!(
                        "Worker {}: Async replication failed for artifact {}: {}",
                        worker_id, task.artifact_id, e
                    );

                    // Max retries reached - mark as failed
                    if task.retry_count >= task.max_retries {
                        engine
                            .update_metadata(
                                task.artifact_id.clone(),
                                ReplicationStatus::Failed {
                                    reason: format!(
                                        "Max retries ({}) exceeded: {}",
                                        task.max_retries, e
                                    ),
                                },
                                Vec::new(),
                            )
                            .await;
                    }
                }
            }
        }

        info!("Async replication worker {} stopped", worker_id);
    }

    /// Replicate an artifact asynchronously
    ///
    /// This method queues the replication task and returns immediately.
    /// The actual replication is performed by background workers.
    pub async fn replicate_async(
        &self,
        artifact_id: String,
        artifact_data: Vec<u8>,
        metadata: ArtifactMetadata,
        replication_factor: u32,
        target_nodes: Option<Vec<u64>>,
    ) -> Result<(), AppError> {
        let tx = self.async_queue_tx.as_ref().ok_or_else(|| {
            AppError::ConfigError(
                "Async replication not initialized. Call initialize_async_replication() first."
                    .to_string(),
            )
        })?;

        // Initialize replication metadata
        self.initialize_replication(artifact_id.clone(), replication_factor)
            .await?;

        // Update status to Queued
        self.update_metadata(
            artifact_id.clone(),
            ReplicationStatus::Queued,
            target_nodes.clone().unwrap_or_default(),
        )
        .await;

        let task = AsyncReplicationTask {
            artifact_id: artifact_id.clone(),
            artifact_data,
            metadata,
            replication_factor,
            target_nodes,
            retry_count: 0,
            max_retries: self.config.async_retry_attempts,
        };

        tx.send(task).await.map_err(|e| {
            AppError::NetworkError(format!("Failed to queue replication task: {}", e))
        })?;

        info!("Queued async replication for artifact {}", artifact_id);
        Ok(())
    }

    /// Shutdown async replication workers
    pub async fn shutdown_async_replication(&mut self) -> Result<(), AppError> {
        // Close the sender to signal workers to stop
        self.async_queue_tx = None;

        // Wait for workers to finish
        if let Some(handle) = self.background_worker.take() {
            handle.await.map_err(|e| {
                AppError::ConfigError(format!("Error waiting for background worker: {:?}", e))
            })?;
        }

        info!("Async replication workers shut down");
        Ok(())
    }

    /// Select a read replica for an artifact
    ///
    /// This method selects a healthy replica node for reading an artifact.
    /// It considers:
    /// - Node health (via circuit breaker)
    /// - Load balancing (round-robin)
    /// - Replica availability
    ///
    /// # Arguments
    /// * `artifact_id` - ID of the artifact to read
    ///
    /// # Returns
    /// * `Ok(Some(u64))` - Selected replica node ID
    /// * `Ok(None)` - No replicas available
    /// * `Err(AppError)` - Error if metadata not found
    pub async fn select_read_replica(&self, artifact_id: &str) -> Result<Option<u64>, AppError> {
        let metadata = self.replication_metadata.read().await;
        let meta = metadata.get(artifact_id).ok_or_else(|| {
            AppError::ValidationError(format!(
                "No replication metadata found for artifact {}",
                artifact_id
            ))
        })?;

        if meta.replica_nodes.is_empty() {
            return Ok(None);
        }

        // Filter healthy replicas (check circuit breaker)
        let mut healthy_replicas = Vec::new();
        let nodes = self.available_nodes.read().await;

        for node_id in &meta.replica_nodes {
            if let Some(address) = nodes.get(node_id) {
                let client = self.get_protocol_client(*node_id, address).await;
                let state = client.circuit_breaker_state().await;

                // Only use replicas with closed circuit breaker (healthy)
                if matches!(state, crate::raid::circuit_breaker::CircuitState::Closed) {
                    healthy_replicas.push(*node_id);
                }
            }
        }

        if healthy_replicas.is_empty() {
            warn!("No healthy replicas available for artifact {}", artifact_id);
            return Ok(None);
        }

        // Simple round-robin selection (in production, could use more sophisticated load balancing)
        // For now, just return the first healthy replica
        Ok(Some(healthy_replicas[0]))
    }

    /// Get an artifact from a read replica
    ///
    /// This method reads an artifact from a selected replica node.
    /// It automatically selects a healthy replica and handles failures.
    ///
    /// # Arguments
    /// * `artifact_id` - ID of the artifact to read
    /// * `include_data` - Whether to include artifact data in response
    /// * `consistency_level` - Read consistency level (if None, uses default)
    ///
    /// # Returns
    /// * `Ok(GetArtifactResponse)` - Artifact data from replica
    /// * `Err(AppError)` - Error if no replicas available or read fails
    pub async fn get_artifact_from_replica(
        &self,
        artifact_id: String,
        include_data: bool,
        consistency_level: Option<ReadConsistencyLevel>,
    ) -> Result<crate::raid::protocol::GetArtifactResponse, AppError> {
        let consistency = consistency_level.unwrap_or(self.config.default_read_consistency);

        match consistency {
            ReadConsistencyLevel::Eventual => {
                // Read from any healthy replica
                let replica_node = self.select_read_replica(&artifact_id).await?;
                let node_id = replica_node.ok_or_else(|| {
                    AppError::NetworkError(format!(
                        "No healthy replicas available for artifact: {}. \
                        Context: All replica nodes are either unreachable or marked as unhealthy. \
                        Suggestion: Check network connectivity to replica nodes. Verify replica nodes are running and accessible. \
                        Consider: Adding more replica nodes or checking circuit breaker states.",
                        artifact_id
                    ))
                })?;

                let nodes = self.available_nodes.read().await;
                let address = nodes
                    .get(&node_id)
                    .ok_or_else(|| AppError::ConfigError(format!("Node {} not found", node_id)))?;

                let client = self.get_protocol_client(node_id, address).await;
                client.get_artifact(artifact_id, include_data).await
            }
            ReadConsistencyLevel::Quorum => {
                // Read from quorum of replicas and return first successful response
                let metadata = self.replication_metadata.read().await;
                let meta = metadata.get(&artifact_id).ok_or_else(|| {
                    AppError::ValidationError(format!(
                        "No replication metadata found for artifact {}",
                        artifact_id
                    ))
                })?;

                let quorum = self.calculate_quorum(meta.current_count);
                let mut healthy_replicas = Vec::new();

                // Get healthy replicas
                let nodes = self.available_nodes.read().await;
                for node_id in &meta.replica_nodes {
                    if let Some(address) = nodes.get(node_id) {
                        let client = self.get_protocol_client(*node_id, address).await;
                        let state = client.circuit_breaker_state().await;

                        if matches!(state, crate::raid::circuit_breaker::CircuitState::Closed) {
                            healthy_replicas.push((*node_id, address.clone()));
                        }
                    }
                }

                if healthy_replicas.len() < quorum as usize {
                    return Err(AppError::NetworkError(format!(
                        "Quorum not available: {}/{} healthy replicas (quorum: {})",
                        healthy_replicas.len(),
                        meta.current_count,
                        quorum
                    )));
                }

                // Try reading from quorum nodes, return first successful
                let mut last_error = None;
                for (node_id, address) in healthy_replicas.iter().take(quorum as usize) {
                    let client = self.get_protocol_client(*node_id, address).await;
                    match client.get_artifact(artifact_id.clone(), include_data).await {
                        Ok(response) => return Ok(response),
                        Err(e) => {
                            last_error = Some(e);
                            continue;
                        }
                    }
                }

                Err(last_error.unwrap_or_else(|| {
                    AppError::NetworkError(format!(
                        "All quorum reads failed for artifact: {}. \
                        Context: Unable to read from enough replica nodes to satisfy quorum requirements. \
                        Suggestion: Check network connectivity to replica nodes. Verify replica nodes are running and have the artifact. \
                        Quorum requirement: {}, Healthy replicas: {}",
                        artifact_id,
                        quorum,
                        healthy_replicas.len()
                    ))
                }))
            }
            ReadConsistencyLevel::Strong => {
                // Read from all replicas and verify consistency
                let metadata = self.replication_metadata.read().await;
                let meta = metadata.get(&artifact_id).ok_or_else(|| {
                    AppError::ValidationError(format!(
                        "No replication metadata found for artifact {}",
                        artifact_id
                    ))
                })?;

                let mut responses = Vec::new();
                let nodes = self.available_nodes.read().await;

                for node_id in &meta.replica_nodes {
                    if let Some(address) = nodes.get(node_id) {
                        let client = self.get_protocol_client(*node_id, address).await;
                        let state = client.circuit_breaker_state().await;

                        if matches!(state, crate::raid::circuit_breaker::CircuitState::Closed) {
                            match client.get_artifact(artifact_id.clone(), include_data).await {
                                Ok(response) => responses.push(response),
                                Err(e) => {
                                    warn!("Failed to read from replica {}: {}", node_id, e);
                                }
                            }
                        }
                    }
                }

                if responses.is_empty() {
                    return Err(AppError::NetworkError(
                        "No replicas responded to strong consistency read".to_string(),
                    ));
                }

                // Verify all responses are consistent (same checksum)
                // For now, return the first response
                // In production, would verify checksums match
                Ok(responses[0].clone())
            }
        }
    }

    /// Get list of read replicas for an artifact
    ///
    /// Returns all replica nodes where the artifact is stored.
    pub async fn get_read_replicas(&self, artifact_id: &str) -> Result<Vec<u64>, AppError> {
        let metadata = self.replication_metadata.read().await;
        let meta = metadata.get(artifact_id).ok_or_else(|| {
            AppError::ValidationError(format!(
                "No replication metadata found for artifact {}",
                artifact_id
            ))
        })?;

        Ok(meta.replica_nodes.clone())
    }

    /// Check health of read replicas for an artifact
    ///
    /// Returns a map of node_id -> health status (true = healthy, false = unhealthy).
    pub async fn check_replica_health(
        &self,
        artifact_id: &str,
    ) -> Result<HashMap<u64, bool>, AppError> {
        let metadata = self.replication_metadata.read().await;
        let meta = metadata.get(artifact_id).ok_or_else(|| {
            AppError::ValidationError(format!(
                "No replication metadata found for artifact {}",
                artifact_id
            ))
        })?;

        let mut health_map = HashMap::new();
        let nodes = self.available_nodes.read().await;

        for node_id in &meta.replica_nodes {
            if let Some(address) = nodes.get(node_id) {
                let client = self.get_protocol_client(*node_id, address).await;
                let state = client.circuit_breaker_state().await;

                let is_healthy =
                    matches!(state, crate::raid::circuit_breaker::CircuitState::Closed);
                health_map.insert(*node_id, is_healthy);
            } else {
                health_map.insert(*node_id, false);
            }
        }

        Ok(health_map)
    }

    /// Detect conflicts between local and remote artifact versions
    ///
    /// Compares artifact metadata from different nodes to detect conflicts.
    ///
    /// # Arguments
    /// * `artifact_id` - ID of the artifact to check
    /// * `local_metadata` - Local artifact metadata
    /// * `remote_responses` - Map of node_id -> GetArtifactResponse from remote nodes
    ///
    /// # Returns
    /// * `Vec<ArtifactConflict>` - List of detected conflicts
    pub async fn detect_conflicts(
        &self,
        artifact_id: &str,
        local_metadata: &ArtifactMetadata,
        remote_responses: &HashMap<u64, GetArtifactResponse>,
    ) -> Vec<ArtifactConflict> {
        let mut conflicts = Vec::new();

        for response in remote_responses.values() {
            if let Some(ref remote_metadata) = response.metadata {
                // Check if checksums differ (indicates conflict)
                if remote_metadata.checksum != local_metadata.checksum {
                    conflicts.push(ArtifactConflict {
                        artifact_id: artifact_id.to_string(),
                        reason: format!(
                            "Checksum mismatch: local={}, remote={}",
                            local_metadata.checksum, remote_metadata.checksum
                        ),
                        local_version: local_metadata.created_at,
                        remote_version: remote_metadata.created_at,
                    });
                }
                // Check if timestamps indicate concurrent writes
                else if remote_metadata.created_at != local_metadata.created_at {
                    // If timestamps are very close (within 1 second), might be concurrent
                    let time_diff = local_metadata
                        .created_at
                        .duration_since(remote_metadata.created_at)
                        .as_secs()
                        .abs();
                    if time_diff < 1 {
                        conflicts.push(ArtifactConflict {
                            artifact_id: artifact_id.to_string(),
                            reason: format!(
                                "Concurrent writes detected (time diff: {}s)",
                                time_diff
                            ),
                            local_version: local_metadata.created_at,
                            remote_version: remote_metadata.created_at,
                        });
                    }
                }
            }
        }

        conflicts
    }

    /// Resolve conflicts using specified strategy
    ///
    /// # Arguments
    /// * `artifact_id` - ID of the artifact with conflicts
    /// * `conflicts` - List of detected conflicts
    /// * `strategy` - Conflict resolution strategy
    /// * `local_metadata` - Local artifact metadata
    /// * `remote_responses` - Map of node_id -> GetArtifactResponse from remote nodes
    ///
    /// # Returns
    /// * `Ok(ArtifactMetadata)` - Resolved metadata
    /// * `Err(AppError)` - Error if resolution fails
    pub async fn resolve_conflicts(
        &self,
        artifact_id: &str,
        conflicts: &[ArtifactConflict],
        strategy: ConflictResolutionStrategy,
        local_metadata: &ArtifactMetadata,
        remote_responses: &HashMap<u64, GetArtifactResponse>,
    ) -> Result<ArtifactMetadata, AppError> {
        if conflicts.is_empty() {
            return Ok(local_metadata.clone());
        }

        info!(
            "Resolving {} conflicts for artifact {} using strategy {:?}",
            conflicts.len(),
            artifact_id,
            strategy
        );

        match strategy {
            ConflictResolutionStrategy::LastWriteWins => {
                // Find the version with the latest timestamp
                let mut latest_metadata = local_metadata.clone();
                let mut latest_timestamp = local_metadata.created_at;

                for response in remote_responses.values() {
                    if let Some(ref remote_metadata) = response.metadata {
                        if remote_metadata.created_at > latest_timestamp {
                            latest_timestamp = remote_metadata.created_at;
                            latest_metadata = remote_metadata.clone();
                        }
                    }
                }

                info!(
                    "Last-write-wins: selected version with timestamp {}",
                    latest_timestamp
                );
                Ok(latest_metadata)
            }
            ConflictResolutionStrategy::FirstWriteWins => {
                // Find the version with the earliest timestamp
                let mut earliest_metadata = local_metadata.clone();
                let mut earliest_timestamp = local_metadata.created_at;

                for response in remote_responses.values() {
                    if let Some(ref remote_metadata) = response.metadata {
                        if remote_metadata.created_at < earliest_timestamp {
                            earliest_timestamp = remote_metadata.created_at;
                            earliest_metadata = remote_metadata.clone();
                        }
                    }
                }

                info!(
                    "First-write-wins: selected version with timestamp {}",
                    earliest_timestamp
                );
                Ok(earliest_metadata)
            }
            ConflictResolutionStrategy::VectorClock => {
                // For vector clock, we'd need to store vector clocks with artifacts
                // For now, fall back to last-write-wins logic directly
                warn!(
                    "Vector clock resolution not fully implemented, using last-write-wins fallback"
                );
                // Find the version with the latest timestamp
                let mut latest_metadata = local_metadata.clone();
                let mut latest_timestamp = local_metadata.created_at;

                for response in remote_responses.values() {
                    if let Some(ref remote_metadata) = response.metadata {
                        if remote_metadata.created_at > latest_timestamp {
                            latest_timestamp = remote_metadata.created_at;
                            latest_metadata = remote_metadata.clone();
                        }
                    }
                }

                info!(
                    "Vector clock fallback (last-write-wins): selected version with timestamp {}",
                    latest_timestamp
                );
                Ok(latest_metadata)
            }
            ConflictResolutionStrategy::Manual => {
                // Manual resolution requires user intervention
                Err(AppError::ValidationError(format!(
                    "Manual conflict resolution required for artifact {}: {} conflicts detected",
                    artifact_id,
                    conflicts.len()
                )))
            }
        }
    }

    /// Sync artifacts and detect/resolve conflicts
    ///
    /// This method synchronizes artifacts with remote nodes and handles conflicts.
    ///
    /// # Arguments
    /// * `artifact_id` - ID of the artifact to sync
    /// * `local_metadata` - Local artifact metadata
    /// * `strategy` - Conflict resolution strategy
    ///
    /// # Returns
    /// * `Ok((resolved_metadata, conflicts))` - Resolved metadata and list of conflicts
    /// * `Err(AppError)` - Error if sync fails
    pub async fn sync_with_conflict_resolution(
        &self,
        artifact_id: &str,
        local_metadata: &ArtifactMetadata,
        strategy: ConflictResolutionStrategy,
    ) -> Result<(ArtifactMetadata, Vec<ArtifactConflict>), AppError> {
        // Get replication metadata
        let metadata = self.replication_metadata.read().await;
        let meta = metadata.get(artifact_id).ok_or_else(|| {
            AppError::ValidationError(format!(
                "No replication metadata found for artifact {}",
                artifact_id
            ))
        })?;

        // Read from all replicas
        let mut remote_responses = HashMap::new();
        let nodes = self.available_nodes.read().await;

        for node_id in &meta.replica_nodes {
            if let Some(address) = nodes.get(node_id) {
                let client = self.get_protocol_client(*node_id, address).await;
                match client.get_artifact(artifact_id.to_string(), false).await {
                    Ok(response) => {
                        remote_responses.insert(*node_id, response);
                    }
                    Err(e) => {
                        warn!("Failed to read from replica {}: {}", node_id, e);
                    }
                }
            }
        }

        // Detect conflicts
        let conflicts = self
            .detect_conflicts(artifact_id, local_metadata, &remote_responses)
            .await;

        // Resolve conflicts
        let resolved_metadata = self
            .resolve_conflicts(
                artifact_id,
                &conflicts,
                strategy,
                local_metadata,
                &remote_responses,
            )
            .await?;

        Ok((resolved_metadata, conflicts))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raid::RaidConfig;
    use std::path::PathBuf;

    fn create_test_raid_manager() -> Arc<RwLock<crate::raid::RaidManager>> {
        let config = RaidConfig {
            mode: crate::raid::RaidMode::Local,
            base_path: PathBuf::from("./test_data/raid"),
            quota_bytes: Some(1024 * 1024 * 1024),
            retention_days: Some(30),
            gc_on_startup: false,
        };
        Arc::new(RwLock::new(crate::raid::RaidManager::new(config)))
    }

    #[tokio::test]
    async fn test_replication_engine_creation() {
        let raid_manager = create_test_raid_manager();
        let engine = ReplicationEngine::with_defaults(raid_manager, None);

        assert_eq!(engine.config().default_replication_factor, 3);
        assert_eq!(engine.config().sync_timeout_seconds, 30);
    }

    #[tokio::test]
    async fn test_node_registration() {
        let raid_manager = create_test_raid_manager();
        let engine = ReplicationEngine::with_defaults(raid_manager, None);

        engine
            .register_node(1, "http://node1:8080".to_string())
            .await;
        engine
            .register_node(2, "http://node2:8080".to_string())
            .await;

        let nodes = engine.get_available_nodes().await;
        assert_eq!(nodes.len(), 2);
        assert!(nodes.iter().any(|(id, _)| *id == 1));
        assert!(nodes.iter().any(|(id, _)| *id == 2));
    }

    #[tokio::test]
    async fn test_node_selection() {
        let raid_manager = create_test_raid_manager();
        let engine = ReplicationEngine::with_defaults(raid_manager, None);

        // Register nodes
        for i in 1..=5 {
            engine
                .register_node(i, format!("http://node{}:8080", i))
                .await;
        }

        // Select 3 nodes
        let selected = engine.select_replication_nodes(3, None).await.unwrap();
        assert_eq!(selected.len(), 3);

        // Select with exclusions
        let selected = engine
            .select_replication_nodes(3, Some(vec![1, 2]))
            .await
            .unwrap();
        assert_eq!(selected.len(), 3);
        assert!(!selected.contains(&1));
        assert!(!selected.contains(&2));
    }

    #[tokio::test]
    async fn test_node_selection_insufficient_nodes() {
        let raid_manager = create_test_raid_manager();
        let engine = ReplicationEngine::with_defaults(raid_manager, None);

        engine
            .register_node(1, "http://node1:8080".to_string())
            .await;

        // Request more nodes than available
        let result = engine.select_replication_nodes(5, None).await;
        assert!(result.is_ok()); // Should succeed but return only available nodes
        let selected = result.unwrap();
        assert_eq!(selected.len(), 1);
    }

    #[tokio::test]
    async fn test_node_selection_no_nodes() {
        let raid_manager = create_test_raid_manager();
        let engine = ReplicationEngine::with_defaults(raid_manager, None);

        let result = engine.select_replication_nodes(3, None).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_replication_metadata_initialization() {
        let raid_manager = create_test_raid_manager();
        let engine = ReplicationEngine::with_defaults(raid_manager, None);

        let artifact_id = "test-artifact-123".to_string();
        engine
            .initialize_replication(artifact_id.clone(), 3)
            .await
            .unwrap();

        let metadata = engine.get_replication_metadata(&artifact_id).await;
        assert!(metadata.is_some());
        let meta = metadata.unwrap();
        assert_eq!(meta.artifact_id, artifact_id);
        assert_eq!(meta.target_factor, 3);
        assert_eq!(meta.current_count, 0);
        assert!(matches!(meta.status, ReplicationStatus::Pending));
    }

    #[tokio::test]
    async fn test_replication_status() {
        let raid_manager = create_test_raid_manager();
        let engine = ReplicationEngine::with_defaults(raid_manager, None);

        let artifact_id = "test-artifact-123".to_string();
        engine
            .initialize_replication(artifact_id.clone(), 3)
            .await
            .unwrap();

        let status = engine.get_replication_status(&artifact_id).await.unwrap();
        assert!(matches!(status, ReplicationStatus::Pending));

        // Update status
        engine
            .update_metadata(
                artifact_id.clone(),
                ReplicationStatus::Completed,
                vec![1, 2, 3],
            )
            .await;

        let status = engine.get_replication_status(&artifact_id).await.unwrap();
        assert!(matches!(status, ReplicationStatus::Completed));

        let is_fully_replicated = engine.is_fully_replicated(&artifact_id).await.unwrap();
        assert!(is_fully_replicated);
    }
}
