//! Shared test-only helpers: one process-wide env lock plus an RAII guard.
//!
//! Environment variables are process-global, so env-mutating tests must
//! serialize against *every* other env-mutating test in the same test
//! binary — not just the ones in their own module. The historical pattern
//! (`static ENV_LOCK` declared inside a test fn, or one static per module)
//! synchronized nothing across modules, which made `--test-threads=2` runs
//! flaky while `--test-threads=1` stayed green.
//!
//! Use [`env_lock`] as a drop-in replacement for the old per-module statics,
//! or [`EnvGuard`] when the test also wants the previous values restored on
//! drop (including on panic).
//!
//! This module is compiled only for `cfg(test)` and the `test-utils`
//! feature (integration tests that opt into `test-utils`), never into a
//! production build.
//!
//! Rust 2024 note: `std::env::set_var` / `remove_var` become `unsafe`
//! there because mutating the environment is only sound when no other
//! thread reads it concurrently. Holding this lock for the whole mutation
//! window is exactly that precondition, so this module is the single audit
//! point for the eventual `unsafe` migration: keep every env mutation in
//! tests behind [`env_lock`] / [`EnvGuard`].

use std::ffi::{OsStr, OsString};
use std::sync::{Mutex, MutexGuard};

/// The one env lock for the whole test binary.
static ENV_LOCK: Mutex<()> = Mutex::new(());

/// Lock the shared env mutex for the lifetime of the returned guard.
///
/// Poisoning is recovered (`into_inner`): a panicking test must not wedge
/// every later env test in the binary. The env itself may be left dirty by
/// the panicking test — prefer [`EnvGuard`], which restores values on drop
/// even while unwinding.
///
/// Not reentrant: taking it twice on the same thread deadlocks. A test that
/// already holds the guard must not call a helper that locks again.
pub fn env_lock() -> MutexGuard<'static, ()> {
    ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// Same mutex as [`env_lock`], named for tests that serialize on other
/// process-global state: metrics counters/gauges with
/// `reset_*_for_test` + exact snapshot assertions, global stores, and the
/// like. Those races are the same shape as the env races — a snapshot test
/// asserting `total == 1` loses to any parallel test that increments or
/// resets the same counter — so they share the one lock instead of the
/// historical per-domain `*_TEST_LOCK` statics, which never excluded each
/// other (or the env tests). Not reentrant, same as [`env_lock`]: a test
/// holding one must not take the other.
pub fn global_state_lock() -> MutexGuard<'static, ()> {
    env_lock()
}

/// RAII env mutation: holds [`env_lock`] and restores every touched
/// variable to its previous value (or absence) on drop.
///
/// ```ignore
/// let mut env = crate::test_support::EnvGuard::new();
/// env.set_var("POOLAI_EXAMPLE", "1");
/// env.remove_var("POOLAI_OTHER");
/// // assertions; previous values restored when `env` drops
/// ```
pub struct EnvGuard {
    _guard: MutexGuard<'static, ()>,
    saved: Vec<(OsString, Option<OsString>)>,
}

impl EnvGuard {
    /// Take the shared env lock without touching any variable yet.
    pub fn new() -> Self {
        Self {
            _guard: env_lock(),
            saved: Vec::new(),
        }
    }

    /// Take the lock and set `key` to `value`, remembering the old value.
    pub fn set<K: AsRef<OsStr>, V: AsRef<OsStr>>(key: K, value: V) -> Self {
        let mut guard = Self::new();
        guard.set_var(key, value);
        guard
    }

    /// Take the lock and remove `key`, remembering the old value.
    pub fn remove<K: AsRef<OsStr>>(key: K) -> Self {
        let mut guard = Self::new();
        guard.remove_var(key);
        guard
    }

    /// Set `key` to `value`; the first touch of a key records its
    /// pre-guard value for restoration on drop.
    pub fn set_var<K: AsRef<OsStr>, V: AsRef<OsStr>>(&mut self, key: K, value: V) {
        self.remember(key.as_ref());
        std::env::set_var(key, value);
    }

    /// Remove `key`; the first touch of a key records its pre-guard value
    /// for restoration on drop.
    pub fn remove_var<K: AsRef<OsStr>>(&mut self, key: K) {
        self.remember(key.as_ref());
        std::env::remove_var(key);
    }

    fn remember(&mut self, key: &OsStr) {
        if !self.saved.iter().any(|(k, _)| k == key) {
            self.saved.push((key.to_os_string(), std::env::var_os(key)));
        }
    }
}

impl Default for EnvGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        // Restore in reverse touch order; the lock is still held here
        // because `_guard` drops after this body runs.
        for (key, previous) in self.saved.iter().rev() {
            match previous {
                Some(value) => std::env::set_var(key, value),
                None => std::env::remove_var(key),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Each test uses its own key so the pre-guard setup below cannot race
    // a sibling test touching the same variable.
    #[test]
    fn env_guard_restores_previous_value() {
        const KEY: &str = "POOLAI_TEST_SUPPORT_PROBE_RESTORE";
        std::env::set_var(KEY, "before");
        {
            let mut guard = EnvGuard::new();
            guard.set_var(KEY, "during");
            assert_eq!(std::env::var(KEY).as_deref(), Ok("during"));
            guard.remove_var(KEY);
            assert!(std::env::var_os(KEY).is_none());
        }
        assert_eq!(std::env::var(KEY).as_deref(), Ok("before"));
        std::env::remove_var(KEY);
    }

    #[test]
    fn env_guard_removes_variable_that_was_absent() {
        const KEY: &str = "POOLAI_TEST_SUPPORT_PROBE_ABSENT";
        let mut guard = EnvGuard::remove(KEY);
        assert!(std::env::var_os(KEY).is_none());
        guard.set_var(KEY, "set");
        // Second touch must not overwrite the remembered absence.
        guard.set_var(KEY, "set-again");
        assert_eq!(std::env::var(KEY).as_deref(), Ok("set-again"));
        drop(guard);
        assert!(std::env::var_os(KEY).is_none());
    }

    #[test]
    fn env_guard_set_constructor_restores_absence() {
        const KEY: &str = "POOLAI_TEST_SUPPORT_PROBE_CTOR";
        {
            let _guard = EnvGuard::set(KEY, "ctor");
            assert_eq!(std::env::var(KEY).as_deref(), Ok("ctor"));
        }
        assert!(std::env::var_os(KEY).is_none());
    }
}
