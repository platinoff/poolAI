# Topcoat write pages: authorization design pass (2026-12-15)

**Band:** TC-9b (write pages), part of the plan
[`GSV/docs/superpowers/plans/2026-12-15-topcoat-default-ui-switch.md`](../../../GSV/docs/superpowers/plans/2026-12-15-topcoat-default-ui-switch.md).
**Trigger:** Topcoat `#[shard]`/`#[procedure]` endpoints are reachable directly and bypass page/layout
guards (documented by the framework, see the LogRocket walkthrough of Topcoat 0.10), so every
write endpoint must authorize itself.

## What poolAI does today (verified in this tree)

- Authentication is a **Bearer JWT in the `Authorization` header**
  (`src/network/auth.rs:419` `auth_middleware`). There is no cookie session, so a browser cannot
  attach credentials automatically and the classic cookie-CSRF model does not apply.
- Write handlers take **extractor guards**: `RequireWriteJobs` (`write:jobs` or `write:all`) and
  `RequireWriteAll` (`write:all`) at `src/network/auth.rs:799-836`. The guards read `Claims` from
  request extensions set by the middleware.
- The UI stores the role in `localStorage` for UX only (disabled buttons); the server guard is the
  authority (e.g. `memory_page`, `applyMemoryRole`).

## Rule for every Topcoat write procedure

1. **Guard first.** Each `#[procedure]`/write `#[shard]` starts with a shared helper

   ```rust
   // planned shape (topcoat_ui.rs)
   fn require_write(cx: &Cx, any_of: &[&str]) -> Result<Claims, WriteError> { ... }
   ```

   which reads `Authorization` from the request headers, validates the JWT with the same
   `poolai::network::auth` code, and checks `has_any_permission` with the same permission
   strings. No duplicated auth logic, no `localStorage` trust.
2. **Fail closed.** Missing/invalid token -> 401; wrong permission -> 403, with the same
   `AUTH_NOT_AUTHENTICATED` / `AUTH_FORBIDDEN` error codes the API uses.
3. **No layout assumptions.** The guard lives in the procedure itself, never in a layout or a
   page wrapper.
4. **CSRF.** Not required while auth is header-based. If poolAI ever adds a cookie session,
   Topcoat forms need a CSRF token and this section must be revised first.
5. **Tests.** For each write procedure: no header -> 401; `write:jobs` where `write:all` is
   required -> 403; allowed case -> the mutation happens. The axum handler keeps its own test so
   the fallback stays covered.

## Non-goals

No session/Fluent/Tailwind migration; no change to the API guards; the old axum write pages
stay until TC-9c flips the default and TC-9d deletes them.
