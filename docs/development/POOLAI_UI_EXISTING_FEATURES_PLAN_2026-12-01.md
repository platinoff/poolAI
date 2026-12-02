# PoolAI UI — expose existing functionality that is not in the interface (2026-12-01)

**Goal:** according to poolAI steady state, implement in `/ui` functionality that already
exists in the code/API/FM but has no (non-enterprise) interface. Rust-first, read-only
first, no npm/Node, no `enterprise` silently enabled, no claims of unimplemented features.

## 1. Steady-state truth

**2026-12-02 reconciliation:** original table below is baseline; UIX-6.1..6.7 are now done. Current poolAI `/ui` has baseline pages + read-only `/ui/jobs`, `/ui/memory`, `/ui/discovery`, `/ui/rewards`, `/ui/ops`, `/ui/instances`, `/ui/topology`, `/ui/grid`. GSV global rules + `:8091` policy-down + no `git add -A` apply.

`create_ui_routes()` (`src/ui/mod.rs`) currently renders **10 pages + Help**:
`/`, `/auth`, `/login`, `/status`, `/health`, `/metrics`, `/workers`, `/libs`, `/vm`,
`/raid`, `/help`. Admin pages exist but are `#[cfg(feature = "enterprise")]`. No processing
or output was injected; this is a read-only gap analysis.

**Merged API modules** (`create_api_routes()`, `src/network/api/mod.rs`) expose far more than
`/ui` shows. Verified live on `:8091` (200 unless noted):

| API (exists, FM-backed) | Shape | In `/ui` today? |
|---|---|---|
| `GET /api/v1/jobs` (+`POST`, `PATCH`, `lease`, `schedule`) **FM-021/026** | `{store_backend, jobs[]}` | only enterprise `/ui/admin/jobs` |
| `GET /api/v1/memory/shards` (+`POST`) | `{shards[]}` | no |
| `GET /api/v1/rewards`, `/rewards/statistics`, `/rewards/top`, `/rewards/{id}`, `/progress` | `{}`/`{}`/`[]` | no |
| `GET /api/v1/discovery/peers`, `/peers/{id}`, `/virtual-nodes`, `register*` | `{peers[]}` / `{nodes[]}` | no (poolAI reads grid separately) |
| `GET /api/v1/topology/nodes`, `/nodes/{id}` | `{nodes{}}` | only enterprise `/ui/admin/topology` |
| `GET /api/v1/instance`, `/instance/{id}`, `/instance/previews`, `/state` | `{instances[]}` | only enterprise `/ui/admin/instances` |
| `GET /api/v1/ops/ratio96` | ratio96 wire | no |
| `GET /api/v1/grid/pricing`, `*-metrics`, `telegram-seats`, `payout-batch`, `network-profiles`, `seed-inventory`, `governance-metrics`, `fee-split-metrics`, `update-policy`, `trust-metrics` | JSON | no poolAI page (GSV renders grid separately; `/grid/pricing` needs `task_profile`) |
| `GET /api/v1/workers/...`, `/raid/...`, `/libraries`, `/vm/instances` | JSON | already in `/ui/workers`, `/ui/raid`, `/ui/libs`, `/ui/vm` |
| `POST /api/v1/v1/chat/completions` | OpenAI-ish | no UI (intentionally API-only) |

**Not actually exposed:** `ai_ml.rs` and `raft_rpc.rs` are `pub mod` but **not merged** in
`create_api_routes`, so they are not reachable — they must not be planned as live UI.

**Non-array wrappers** (`{jobs}`, `{shards}`, `{peers}`, `{nodes}`, `{instances}`) mean a
plain `renderTable` would not render; pages must unwrap or use `renderKv`.

## 2. Logical order (plan bands)

| Band | Slice | Gate | Owner |
|---|---|---|---|
| **UIX-6.1** (executing) | read-only `/ui/jobs` + nav; render `jobs[]`, empty-state; no write ops | fmt/clippy/focused test; live | no |
| **UIX-6.2** | read-only `/ui/memory` (`memory/shards`) + nav | same | no |
| **UIX-6.3** | read-only `/ui/discovery` (`peers` + `virtual-nodes`) + nav | same | no |
| **UIX-6.4** | read-only `/ui/rewards` (`rewards` + `statistics` + `top`) + nav | same | no |
| **UIX-6.5** **done** `b0ed5b9d4` | read-only `/ui/ops` (`ops/ratio96`) + nav | same | no |
| **UIX-6.6** **done** `b0ed5b9d4` | non-enterprise read-only `/ui/instances` + `/ui/topology` (mirror enterprise read pages, no admin actions) | same | no |
| **UIX-6.7** **done** `b0ed5b9d4` | non-enterprise grid read-only panel reusing existing grid endpoints (careful: `task_profile`) | same | no |

**Closeout 2026-12-02 (ticket `t-1796175536773089600`):** UIX-6.5..6.7 implemented in `b0ed5b9d4`; read-only; no write ops; no `enterprise`; `/grid/pricing` not polled without `task_profile`,`model_profile`,`unit_key`. Gates run on poolAI: fmt check; `cargo test --lib`; clippy `poolai-ui-core --all-targets`, `poolai --lib`; `cargo check --lib`. Full `test-ci` = CI.

## 2b. Finish order (non-enterprise interface; GSV ticketed; no owner-gated rows)

| Order | Band | Scope | Gate | Owner |
|---|---|---|---|---|
| 0 | **UI-PLAN** | reconcile `POOLAI_UI_UX_RESEARCH_2026-12-01` + `POOLAI_UI_EXISTING_FEATURES_PLAN` + `UI_UX_IMPROVEMENTS_PLAN` with GSV steady-state; no `:8091`, no `enterprise`, no `git add -A` | docs-only, `git diff --check`, `poolai-vision-sync --check` | no |
| 1 | **UIX-4.1** ✅ | read-only `/ui/help` onboarding + Help nav | existing | no |
| 2 | **UIX-4.2** | `renderKv` empty-state next-step hint + read-only no-fake-write wording where safe; no JS framework | fmt/clippy/check; focused test; no `:8091` | no |
| 3 | **UIX-6.1..6.7** ✅ | read-only existing-API pages `/ui/jobs`, `/ui/memory`, `/ui/discovery`, `/ui/rewards`, `/ui/ops`, `/ui/instances`, `/ui/topology`, `/ui/grid` | no write ops; `/grid/pricing` needs `task_profile`,`model_profile`,`unit_key` | no |
| 4 | **UIX-7** | non-enterprise read-only completeness gate: `cargo fmt`, `cargo clippy`, `cargo check`, `cargo test --lib --test-threads=1`, `poolai-openapi-gap-audit`, `poolai-vision-sync --check`, targeted UI tests | no `test-ci` local; no `:8091` | no |
| 5 | **UX-3** | real Pa11y/Playwright verdict | authorized CI dispatch; no local npm; no `:8091` policy-down bypass | CI-runner |
| 6 | **owner** | write-op parity jobs/memory/rewards; `enterprise` admin; `ai_ml`/`raft_rpc`; role-aware write nav; P6.2 `>=40-suite` CI collapse | owner go / CI | **yes** |

**Stop rule:** non-enterprise read-only interface is considered complete when UIX-4.2 + UIX-7 are green. Full poolAI interface including write-ops/enterprise/unmerged APIs remains owner-gated; do not claim `ai_ml`/`raft_rpc`, do not enable `enterprise`, do not start `:8091`, do not run full `test-ci` locally.
| **owner** | write-op parity for jobs/memory/rewards in UI; `enterprise` admin; `ai_ml`/`raft_rpc` wiring decision | owner | **yes** |

## 3. Out of scope

Enabling `enterprise`; `:8091` exposure; npm/Node; writing from new UI pages; any claim that
unmerged `ai_ml`/`raft_rpc` are live; RB-\*; rebook.
