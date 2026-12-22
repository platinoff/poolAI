//! In-memory user accounts (shared by HTTP auth and `AppState`).
//!
//! Production deployments should replace this with a database-backed store.

use crate::core::time::{self, UtcTimestamp};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;
use uuid::Uuid;

/// Stored-password format (security band 2026-12-18): salted
/// PBKDF2-HMAC-SHA256, `pbkdf2-sha256$<iterations>$<salt_hex>$<hash_hex>`,
/// built only from crates already in the tree (`hmac`, `sha2`, `rand`) —
/// no new dependency. This replaces unsalted `sha256$<hex>` (ECO-11.6);
/// legacy `sha256$…` and pre-ECO-11.6 plaintext values still verify once
/// and are upgraded to PBKDF2 on successful login (see `verify_password`).
/// A memory-hard KDF (argon2) remains the owner-gated follow-up; the
/// versioned prefix keeps that migration a verify-and-rehash step too.
const PASSWORD_HASH_PREFIX: &str = "pbkdf2-sha256$";
const LEGACY_SHA256_PREFIX: &str = "sha256$";
/// OWASP-recommended order of magnitude for PBKDF2-HMAC-SHA256 (600k is the
/// current OWASP figure; 210k keeps debug-build logins/tests usable on the
/// owner's small hardware while staying ~5 orders above a bare SHA-256).
/// Unit tests exercise the same code path with a token cost: a debug-build
/// PBKDF2 at 210k is seconds per hash and dominated the lib suite (~63s).
#[cfg(not(test))]
const PBKDF2_ITERATIONS: u32 = 210_000;
#[cfg(test)]
const PBKDF2_ITERATIONS: u32 = 1_000;
const PBKDF2_SALT_BYTES: usize = 16;

fn pbkdf2_hmac_sha256(password: &[u8], salt: &[u8], iterations: u32) -> [u8; 32] {
    use hmac::{Hmac, Mac};
    // dkLen == hLen (32), so a single PBKDF2 block suffices.
    let mut block = Vec::with_capacity(salt.len() + 4);
    block.extend_from_slice(salt);
    block.extend_from_slice(&1u32.to_be_bytes());
    let mut mac = Hmac::<Sha256>::new_from_slice(password).expect("HMAC accepts any key length");
    mac.update(&block);
    let mut u = mac.finalize().into_bytes();
    let mut out = [0u8; 32];
    out.copy_from_slice(&u);
    for _ in 1..iterations.max(1) {
        let mut mac =
            Hmac::<Sha256>::new_from_slice(password).expect("HMAC accepts any key length");
        mac.update(&u);
        u = mac.finalize().into_bytes();
        for (o, b) in out.iter_mut().zip(u.iter()) {
            *o ^= b;
        }
    }
    out
}

/// Constant-time equality for same-length byte strings (length itself is
/// not secret here: hash/salt lengths are visible in the stored format).
pub(crate) fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn hash_password(password: &str) -> String {
    use rand::RngCore as _;
    let mut salt = [0u8; PBKDF2_SALT_BYTES];
    rand::rng().fill_bytes(&mut salt);
    let hash = pbkdf2_hmac_sha256(password.as_bytes(), &salt, PBKDF2_ITERATIONS);
    format!(
        "{PASSWORD_HASH_PREFIX}{PBKDF2_ITERATIONS}${}${}",
        hex::encode(salt),
        hex::encode(hash)
    )
}

/// `true` when `stored` is a legacy format that should be rehashed to
/// PBKDF2 after a successful verification.
fn password_needs_upgrade(stored: &str) -> bool {
    !stored.starts_with(PASSWORD_HASH_PREFIX)
}

fn password_matches(stored: &str, password: &str) -> bool {
    if let Some(rest) = stored.strip_prefix(PASSWORD_HASH_PREFIX) {
        let mut parts = rest.split('$');
        let (Some(iters), Some(salt_hex), Some(hash_hex), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return false;
        };
        let (Ok(iterations), Ok(salt), Ok(expected)) = (
            iters.parse::<u32>(),
            hex::decode(salt_hex),
            hex::decode(hash_hex),
        ) else {
            return false;
        };
        if iterations == 0 || salt.is_empty() || expected.len() != 32 {
            return false;
        }
        let actual = pbkdf2_hmac_sha256(password.as_bytes(), &salt, iterations);
        constant_time_eq(&actual, &expected)
    } else if let Some(hex_digest) = stored.strip_prefix(LEGACY_SHA256_PREFIX) {
        // Legacy unsalted SHA-256 (ECO-11.6): verify, then upgrade on login.
        match hex::decode(hex_digest) {
            Ok(expected) => constant_time_eq(&Sha256::digest(password.as_bytes()), &expected),
            Err(_) => false,
        }
    } else {
        // Backward compatibility only — no plaintext is ever written by this version.
        constant_time_eq(stored.as_bytes(), password.as_bytes())
    }
}

/// Bootstrap admin password override. Unset/blank keeps the dev default so the
/// existing pa11y/e2e/stand-smoke flows keep working; deployments should set it.
fn bootstrap_admin_password() -> String {
    std::env::var("POOLAI_BOOTSTRAP_ADMIN_PASSWORD")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_DEV_ADMIN_PASSWORD.to_string())
}

/// User roles for role-based access control
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum UserRole {
    Admin,
    Operator,
    Viewer,
}

impl UserRole {
    pub fn get_permissions(&self) -> Vec<String> {
        match self {
            UserRole::Admin => vec![
                "read:all".to_string(),
                "write:all".to_string(),
                "delete:all".to_string(),
                "admin:all".to_string(),
            ],
            UserRole::Operator => vec![
                "read:all".to_string(),
                "write:workers".to_string(),
                "write:models".to_string(),
                "write:jobs".to_string(),
                "read:metrics".to_string(),
            ],
            UserRole::Viewer => vec![
                "read:status".to_string(),
                "read:metrics".to_string(),
                "read:models".to_string(),
            ],
        }
    }
}

/// User information structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub role: UserRole,
    pub active: bool,
    #[serde(with = "crate::core::time::serde_rfc3339_z")]
    pub created_at: UtcTimestamp,
    #[serde(with = "crate::core::time::serde_rfc3339_z")]
    pub updated_at: UtcTimestamp,
}

/// User information for API responses (without password hash)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInfo {
    pub id: Uuid,
    pub username: String,
    pub role: UserRole,
    pub active: bool,
    #[serde(with = "crate::core::time::serde_rfc3339_z")]
    pub created_at: UtcTimestamp,
    #[serde(with = "crate::core::time::serde_rfc3339_z")]
    pub updated_at: UtcTimestamp,
}

impl From<User> for UserInfo {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            username: user.username,
            role: user.role,
            active: user.active,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}

/// Built-in administrator username seeded on first [`UserManager::initialize`].
pub const DEFAULT_DEV_ADMIN_USERNAME: &str = "admin";
/// Built-in administrator password (dev / first-run; in-memory store uses plaintext today).
pub const DEFAULT_DEV_ADMIN_PASSWORD: &str = "admin123";
/// Default username for the env-seeded Telenetis edge service account.
pub const DEFAULT_SERVICE_ACCOUNT_USERNAME: &str = "telenetis";

/// Env-seeded read-only service account: `(user, pass, Viewer)` when
/// `POOLAI_SERVICE_PASS` is present and non-blank; username from
/// `POOLAI_SERVICE_USER` (default [`DEFAULT_SERVICE_ACCOUNT_USERNAME`]).
pub fn env_service_account() -> Option<(String, String, UserRole)> {
    let pass = std::env::var("POOLAI_SERVICE_PASS")
        .ok()?
        .trim()
        .to_string();
    if pass.is_empty() {
        return None;
    }
    let user = std::env::var("POOLAI_SERVICE_USER")
        .ok()
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .unwrap_or_else(|| DEFAULT_SERVICE_ACCOUNT_USERNAME.to_string());
    Some((user, pass, UserRole::Viewer))
}

/// User manager for user account management
pub struct UserManager {
    users: Arc<RwLock<HashMap<Uuid, User>>>,
    username_index: Arc<RwLock<HashMap<String, Uuid>>>,
    initialized: Arc<RwLock<bool>>,
}

impl UserManager {
    pub fn new() -> Self {
        Self {
            users: Arc::new(RwLock::new(HashMap::new())),
            username_index: Arc::new(RwLock::new(HashMap::new())),
            initialized: Arc::new(RwLock::new(false)),
        }
    }

    pub async fn initialize(&self) -> Result<(), String> {
        let mut initialized = self.initialized.write().await;
        if *initialized {
            return Ok(());
        }

        let mut default_users = vec![
            (
                DEFAULT_DEV_ADMIN_USERNAME.to_string(),
                bootstrap_admin_password(),
                UserRole::Admin,
            ),
            (
                "operator".to_string(),
                "op123".to_string(),
                UserRole::Operator,
            ),
            (
                "viewer".to_string(),
                "view123".to_string(),
                UserRole::Viewer,
            ),
        ];
        // Band 233: dedicated read-only service account for the Telenetis
        // edge proxy (ticket "grid: service account for Telenetis edge
        // calls"). Seeded from env so it survives poolAI restarts without
        // rotating the bootstrap admin. `POOLAI_SERVICE_PASS` unset (or
        // blank) → no extra account; username `POOLAI_SERVICE_USER`
        // (default "telenetis"), role Viewer (least privilege for
        // VM/binding/task reads).
        if let Some(account) = env_service_account() {
            if !default_users.iter().any(|(u, _, _)| *u == account.0) {
                default_users.push(account);
            }
        }

        let mut users = self.users.write().await;
        let mut username_index = self.username_index.write().await;
        let now = time::now();

        for (username, password, role) in default_users {
            let id = Uuid::new_v4();
            let user = User {
                id,
                username: username.clone(),
                password_hash: hash_password(&password),
                role,
                active: true,
                created_at: now,
                updated_at: now,
            };
            users.insert(id, user.clone());
            username_index.insert(username, id);
        }

        *initialized = true;
        info!(
            "User manager initialized with {} default users",
            users.len()
        );
        Ok(())
    }

    pub async fn create_user(
        &self,
        username: String,
        password: String,
        role: UserRole,
    ) -> Result<UserInfo, String> {
        if username.is_empty() {
            return Err("Username cannot be empty".to_string());
        }

        let mut users = self.users.write().await;
        let mut username_index = self.username_index.write().await;

        if username_index.contains_key(&username) {
            return Err(format!("Username '{}' already exists", username));
        }

        let now = time::now();
        let id = Uuid::new_v4();
        let user = User {
            id,
            username: username.clone(),
            password_hash: hash_password(&password),
            role,
            active: true,
            created_at: now,
            updated_at: now,
        };

        users.insert(id, user.clone());
        username_index.insert(username, id);

        info!("Created user: {} ({})", user.username, id);
        Ok(user.into())
    }

    pub async fn get_user(&self, id: Uuid) -> Result<Option<UserInfo>, String> {
        let users = self.users.read().await;
        Ok(users.get(&id).map(|u| u.clone().into()))
    }

    pub async fn get_user_by_username(&self, username: &str) -> Result<Option<User>, String> {
        let username_index = self.username_index.read().await;
        if let Some(&id) = username_index.get(username) {
            let users = self.users.read().await;
            Ok(users.get(&id).cloned())
        } else {
            Ok(None)
        }
    }

    pub async fn list_users(&self) -> Result<Vec<UserInfo>, String> {
        let users = self.users.read().await;
        Ok(users.values().map(|u| u.clone().into()).collect())
    }

    pub async fn update_user(
        &self,
        id: Uuid,
        username: Option<String>,
        password: Option<String>,
        role: Option<UserRole>,
        active: Option<bool>,
    ) -> Result<UserInfo, String> {
        let mut users = self.users.write().await;
        let mut username_index = self.username_index.write().await;

        let user = users.get_mut(&id).ok_or_else(|| {
            format!("User not found: {}. Context: Cannot update non-existent user. Suggestion: Check user ID and ensure user exists.", id)
        })?;

        if let Some(new_username) = username {
            if new_username != user.username {
                if username_index.contains_key(&new_username) {
                    return Err(format!("Username '{}' already exists", new_username));
                }
                username_index.remove(&user.username);
                username_index.insert(new_username.clone(), id);
                user.username = new_username;
            }
        }

        if let Some(new_password) = password {
            user.password_hash = hash_password(&new_password);
        }

        if let Some(new_role) = role {
            user.role = new_role;
        }

        if let Some(new_active) = active {
            user.active = new_active;
        }

        user.updated_at = time::now();
        let updated_user = user.clone();

        info!("Updated user: {} ({})", updated_user.username, id);
        Ok(updated_user.into())
    }

    pub async fn delete_user(&self, id: Uuid) -> Result<(), String> {
        let username = {
            let users = self.users.read().await;
            let user = users.get(&id).ok_or_else(|| {
                format!("User not found: {}. Context: Cannot delete non-existent user. Suggestion: Check user ID.", id)
            })?;
            user.username.clone()
        };

        let mut users = self.users.write().await;
        let mut username_index = self.username_index.write().await;

        username_index.remove(&username);
        users.remove(&id);

        info!("Deleted user: {} ({})", username, id);
        Ok(())
    }

    pub async fn verify_password(&self, username: &str, password: &str) -> Result<bool, String> {
        if let Some(user) = self.get_user_by_username(username).await? {
            if !user.active {
                return Ok(false);
            }
            if !password_matches(&user.password_hash, password) {
                return Ok(false);
            }
            // Transparent migration: a legacy `sha256$…`/plaintext record
            // that just verified is rehashed to salted PBKDF2 in place.
            if password_needs_upgrade(&user.password_hash) {
                let mut users = self.users.write().await;
                if let Some(stored) = users.get_mut(&user.id) {
                    if stored.password_hash == user.password_hash {
                        stored.password_hash = hash_password(password);
                    }
                }
            }
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// `true` if this account is still the seeded admin with the default password (first-run / dev).
    pub async fn is_default_bootstrap_admin_account(&self, username: &str) -> Result<bool, String> {
        if let Some(user) = self.get_user_by_username(username).await? {
            Ok(user.username == DEFAULT_DEV_ADMIN_USERNAME
                && matches!(user.role, UserRole::Admin)
                && password_matches(&user.password_hash, DEFAULT_DEV_ADMIN_PASSWORD))
        } else {
            Ok(false)
        }
    }
}

impl Default for UserManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Env is process-global: serialize the service-account tests so a plain
    /// multi-threaded `cargo test` is as safe as the `test-ci` (threads=1)
    /// canon run.

    #[tokio::test]
    #[allow(clippy::await_holding_lock)]
    async fn initialize_seeds_three_without_service_env() {
        let _guard = crate::test_support::env_lock();
        std::env::remove_var("POOLAI_SERVICE_PASS");
        std::env::remove_var("POOLAI_SERVICE_USER");
        let m = UserManager::new();
        m.initialize().await.expect("init");
        assert_eq!(m.list_users().await.unwrap().len(), 3);
        assert!(m.get_user_by_username("telenetis").await.unwrap().is_none());
    }

    #[tokio::test]
    #[allow(clippy::await_holding_lock)]
    async fn initialize_seeds_env_service_account_read_only() {
        let _guard = crate::test_support::env_lock();
        std::env::set_var("POOLAI_SERVICE_PASS", " s3rv-pass ");
        std::env::remove_var("POOLAI_SERVICE_USER");
        assert_eq!(
            env_service_account().map(|(u, p, r)| (u, p, format!("{:?}", r))),
            Some((
                "telenetis".to_string(),
                "s3rv-pass".to_string(),
                "Viewer".to_string()
            ))
        );
        let m = UserManager::new();
        m.initialize().await.expect("init");
        assert_eq!(m.list_users().await.unwrap().len(), 4);
        let svc = m
            .get_user_by_username("telenetis")
            .await
            .unwrap()
            .expect("svc");
        assert_eq!(svc.role, UserRole::Viewer);
        assert!(m.verify_password("telenetis", "s3rv-pass").await.unwrap());
        std::env::remove_var("POOLAI_SERVICE_PASS");
    }

    #[tokio::test]
    #[allow(clippy::await_holding_lock)]
    async fn passwords_are_hashed_and_banner_still_detects_default_admin() {
        let _guard = crate::test_support::env_lock();
        std::env::remove_var("POOLAI_SERVICE_PASS");
        std::env::remove_var("POOLAI_BOOTSTRAP_ADMIN_PASSWORD");
        let m = UserManager::new();
        m.initialize().await.expect("init");
        let admin = m
            .get_user_by_username("admin")
            .await
            .unwrap()
            .expect("admin");
        assert!(admin.password_hash.starts_with(PASSWORD_HASH_PREFIX));
        assert_ne!(admin.password_hash, DEFAULT_DEV_ADMIN_PASSWORD);
        assert!(m
            .verify_password("admin", DEFAULT_DEV_ADMIN_PASSWORD)
            .await
            .unwrap());
        assert!(!m.verify_password("admin", "wrong-password").await.unwrap());
        assert!(m.is_default_bootstrap_admin_account("admin").await.unwrap());
    }

    #[tokio::test]
    #[allow(clippy::await_holding_lock)]
    async fn bootstrap_admin_password_can_be_overridden_by_env() {
        let _guard = crate::test_support::env_lock();
        std::env::remove_var("POOLAI_SERVICE_PASS");
        std::env::set_var("POOLAI_BOOTSTRAP_ADMIN_PASSWORD", "unique-boot-pass");
        let m = UserManager::new();
        m.initialize().await.expect("init");
        assert!(m
            .verify_password("admin", "unique-boot-pass")
            .await
            .unwrap());
        assert!(!m
            .verify_password("admin", DEFAULT_DEV_ADMIN_PASSWORD)
            .await
            .unwrap());
        assert!(!m.is_default_bootstrap_admin_account("admin").await.unwrap());
        std::env::remove_var("POOLAI_BOOTSTRAP_ADMIN_PASSWORD");
    }

    #[tokio::test]
    async fn create_and_update_store_hashes_not_plaintext() {
        let m = UserManager::new();
        let user = m
            .create_user("hashed-user".into(), "first-pass".into(), UserRole::Viewer)
            .await
            .expect("create");
        let stored = m
            .get_user_by_username("hashed-user")
            .await
            .unwrap()
            .expect("user")
            .password_hash;
        assert_ne!(stored, "first-pass");
        assert!(stored.starts_with(PASSWORD_HASH_PREFIX));
        m.update_user(user.id, None, Some("second-pass".into()), None, None)
            .await
            .expect("update");
        assert!(m
            .verify_password("hashed-user", "second-pass")
            .await
            .unwrap());
        assert!(!m
            .verify_password("hashed-user", "first-pass")
            .await
            .unwrap());
    }

    #[test]
    fn pbkdf2_hashes_are_salted_and_verify() {
        let a = hash_password("correct horse");
        let b = hash_password("correct horse");
        assert!(a.starts_with(PASSWORD_HASH_PREFIX));
        assert_ne!(a, b, "random salt must make identical passwords differ");
        assert!(password_matches(&a, "correct horse"));
        assert!(!password_matches(&a, "wrong horse"));
        assert!(!password_needs_upgrade(&a));
        // Malformed stored values never verify (and never panic).
        assert!(!password_matches("pbkdf2-sha256$0$zz$zz", "correct horse"));
        assert!(!password_matches("pbkdf2-sha256$abc", "correct horse"));
        assert!(!password_matches("sha256$not-hex", "correct horse"));
    }

    #[tokio::test]
    async fn legacy_sha256_password_verifies_once_and_upgrades_on_login() {
        let m = UserManager::new();
        let user = m
            .create_user("legacy-user".into(), "legacy-pass".into(), UserRole::Viewer)
            .await
            .expect("create");
        // Simulate a pre-PBKDF2 record: unsalted sha256$<hex>.
        let legacy = format!(
            "{LEGACY_SHA256_PREFIX}{}",
            hex::encode(Sha256::digest(b"legacy-pass"))
        );
        {
            let mut users = m.users.write().await;
            users.get_mut(&user.id).expect("stored").password_hash = legacy;
        }
        assert!(!m
            .verify_password("legacy-user", "wrong-pass")
            .await
            .unwrap());
        assert!(m
            .verify_password("legacy-user", "legacy-pass")
            .await
            .unwrap());
        let stored = m
            .get_user_by_username("legacy-user")
            .await
            .unwrap()
            .expect("user")
            .password_hash;
        assert!(
            stored.starts_with(PASSWORD_HASH_PREFIX),
            "legacy record must be upgraded to PBKDF2 after login, got {stored}"
        );
        assert!(m
            .verify_password("legacy-user", "legacy-pass")
            .await
            .unwrap());
    }

    #[test]
    fn env_service_account_requires_nonblank_pass_and_trims_user() {
        let _guard = crate::test_support::env_lock();
        std::env::set_var("POOLAI_SERVICE_PASS", "   ");
        assert!(env_service_account().is_none());
        std::env::set_var("POOLAI_SERVICE_PASS", "p");
        std::env::set_var("POOLAI_SERVICE_USER", " my-bot ");
        assert_eq!(
            env_service_account().map(|(u, _, _)| u),
            Some("my-bot".to_string())
        );
        std::env::remove_var("POOLAI_SERVICE_PASS");
        std::env::remove_var("POOLAI_SERVICE_USER");
    }
}
