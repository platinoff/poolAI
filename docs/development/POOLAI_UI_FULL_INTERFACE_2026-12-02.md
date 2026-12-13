# PoolAI full interface — owner-gated finish order (2026-12-02)

**Owner pick:** user selected **Full poolAI interface** after `POOLAI_UI_EXISTING_FEATURES_PLAN_2026-12-01.md` + `POOLAI_UI_UX_RESEARCH_2026-12-01.md`. Non-enterprise read-only **UIX-4.2 + UIX-7** is already complete. This plan does **not** claim full completion; it defines owner-gated bands + GSV tickets. **Still forbidden:** `:8091`, tunnels, User-scope MCP, `git add -A`, `git push --no-verify`, mid-drain push, `RUSTUP_TOOLCHAIN`, token rotate, `git push` from peers, secrets, rebook/RB-*, G13/PH-406/PH-1206. Full poolAI `cargo test-ci` = CI-authoritative; local fmt/clippy/check + targeted + `cargo test --lib --test-threads=1`. No silent `enterprise`; use explicit feature flags after owner-go. No `ai_ml`/`raft_rpc` live claim unless wired + tested + OpenAPI + UI evidence.

## 1. What “full” means

Full poolAI interface = non-enterprise read-only **plus** owner-gated completeness:
1. `enterprise` admin UI builds + has no 404 dead affordances + role-aware nav.
2. Write-op parity on existing poolAI write APIs, not invented APIs.
3. `ai_ml` / `raft_rpc` are honestly wired or marked unavailable; no unmerged `pub mod` claims.
4. i18n EN/UK + empty/error/loading + a11y + no raw JSON chunks + no fake write affordances.
5. Full gates + CI `test-ci` + OpenAPI + vision + browser a11y where authorized (no `:8091` policy-down bypass).

## 2. Truth table (2026-12-02, code-inspected)

| Surface | Current truth | Full requirement |
|---|---|---|
| Non-enterprise read-only | `/ui/jobs`, `/ui/memory`, `/ui/discovery`, `/ui/rewards`, `/ui/ops`, `/ui/instances`, `/ui/topology`, `/ui/grid` + baseline; UIX-4.2 + UIX-7 green | keep green |
| `enterprise` admin | `create_admin_routes` only `#[cfg(feature="enterprise")]`; `/ui/admin/users` has non-404 fallback; `/ui/admin`, `/ui/dashboards`, `/ui/components`, `/ui/themes` are not live | explicit `enterprise` build; no dead 404; role-aware |
| Jobs write | API `POST /api/v1/jobs`, `PATCH`, `lease`, `schedule` (FM-021/026) | UI write-op parity + auth/role + contracts; no write on read-only page |
| Memory write | API `POST /api/v1/memory/shards`; GET shards | UI register shard + auth/role + contract; empty/error |
| Rewards write | `src/network/api/rewards.rs` currently **GET only** (`/rewards`, `/rewards/{user_id}`, `/progress`, `/statistics`, `/top`) | decide + implement poolAI write API first; cannot claim write-op parity without API |
| `ai_ml` | `src/network/api/ai_ml.rs` exists; `create_ai_ml_routes` used under `enterprise_api` `/api/enterprise/ai-ml` with `enterprise+ml`; not unmerged | `enterprise+ml` build + contracts + UI; honest disabled state |
| `raft_rpc` | `create_raft_rpc_routes` exists `#[cfg(feature="raft")]`, `Router` not `ApiContext`, **not merged** in server; only tests use it | wire with actual `Arc<RaidRaftNode>`, `raft` feature, no `:8091`, contracts; or mark unavailable |
| P6.2 ui-admin | poolAI P6.2 ui-admin wire contracts partly CI-green; `>=40-suite` collapse CI-only | owner/CI, not local full `test-ci` |
| UX-3 | real Pa11y/Playwright not local `:8091`; prior CI path-filter skips | authorized CI; no local `:8091` policy-down bypass |

## 3. Logical order

| Order | Band | Scope | Gate |
|---|---|---|---|
| 0 | **UIX-8 plan** | owner-go + truth table + no-gates | docs, `poolai-vision-sync`, GSV ticket |
| 1 | **UIX-8.1 enterprise build** | `enterprise` explicit; admin routes + fallback no 404; no silent feature; no `:8091`. **Done slice:** no-404 + explicit `enterprise` + 872/0/1 + OpenAPI rev 506 + `f4678fbc3`. **Role-aware write nav** remains UIX-8.7; do not claim UIX-8.1 fully done until then. | `cargo fmt`, `clippy/check --features enterprise`, `cargo test --features enterprise`, OpenAPI |
| 2 | **UIX-8.2 jobs write parity** | **Corrected target:** `/ui/admin/jobs` (`enterprise`) or a separate write page, **not read-only `/ui/jobs`.** No admin action on read-only pages. **UIX-8.2a done slice:** `auth_middleware` + `RequireWriteJobs` extractor (`write:jobs` for operator / `write:all` for admin) on `POST /api/v1/jobs`, `PATCH /jobs/{id}`, `POST /jobs/schedule`, `POST /jobs/{id}/lease`, `POST /jobs/{id}/lease/renew`; OpenAPI security + 401/403; worker sends optional `POOLAI_WORKER_TOKEN`. **UIX-8.2b done slice:** role-aware write forms on `/ui/admin/jobs` (create / schedule tick / lease / renew / patch) calling only those endpoints; Viewer stays read-only. | UIX-8.2a ✅ + UIX-8.2b ✅; contracts, `poolai-openapi-gap-audit`, UI tests |
| 3 | **UIX-8.3 memory write parity** | `POST /memory/shards`; register shard; no invented APIs. **Done slice:** `/ui/memory` register form (artifact_id, version, shard_id / raid_logical_name, seed_hints) calling the existing POST; role-aware (operator/admin), read-only table kept. API itself unchanged. | contracts, UI tests |
| 4 | **UIX-8.4 rewards write parity** | implement + test poolAI rewards write API first, then UI; **not** claim write parity on GET-only API. **Done slice:** `POST /api/v1/rewards` (existing `RewardSystem::create_reward`, `write:all` admin-only via `RequireWriteAll`, 401/403/400 contracts) + `/ui/rewards` admin-only award form; OpenAPI `createReward` + `Reward`/`CreateRewardRequest`. | API + UI contracts; `poolai-openapi-gap-audit` |
| 5 | **UIX-8.5 ai_ml** | `enterprise+ml`, `/api/enterprise/ai-ml`, UI disabled/live honestly. **Done slice:** `/ui/admin/ai-ml` renders a live view (status/optimization/automl/federated + pipeline list) only when `ml` is compiled in; otherwise an explicit disabled page that calls nothing. Nav link always present (no 404). | `cargo test --features enterprise,ml`, contracts, OpenAPI |
| 6 | **UIX-8.6 raft_rpc** | `raft`, actual `Arc<RaidRaftNode>`, server merge; no `:8091`; not `pub mod` claim | `cargo test-raft-ci`, contracts, no mid-drain |
| 7 | **UIX-8.7 role-aware nav + i18n/a11y** | no dead links, no fake write ops, no raw JSON, empty/error/loading. **Done slice:** role-aware plain nav (Admin link hidden for non-Admins via `data-admin-nav`), EN/UK i18n patch for the memory register form + AI/ML admin page, `aria-live`/loading/error states, dead-link nav gate, write guards on both write pages. | UI + i18n + a11y tests |
| 8 | **UIX-8.8 full gate** | `cargo fmt`, `clippy`, `check`, `cargo test --lib --test-threads=1`, `cargo test-ci` CI, `poolai-openapi-gap-audit`, `poolai-vision-sync --check`, UX-3 CI | CI + local targeted; no claim without evidence |

## 4. Stop rule

Do not mark **Full poolAI interface** done until UIX-8.1..8.8 are `done` with evidence. UIX-8.4 cannot be done while rewards API is GET-only. UIX-8.6 cannot be done while `raft_rpc` is not server-merged. No `:8091`, no `enterprise` silently, no local full `test-ci`, no `git add -A`.
