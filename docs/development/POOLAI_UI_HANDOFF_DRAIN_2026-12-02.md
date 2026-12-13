# PoolAI UI — handoff + drain tickets (2026-12-02)

**Session law:** GSV `AGENTS.md`, `docs/gsv/GSV_AGI_PATH.md`, `docs/gsv/reports/STEADY_STATE_HANDOFF_2026-11-30.md`, `docs/superpowers/plans/2026-11-28-standardization-and-plan-register.md`, `docs/gsv/GSV_ECOSYSTEM_SYMBIOSIS.md`. **No `git add -A`, no `git push --no-verify`, no mid-drain push, no `:8091`, no tunnels, no `RUSTUP_TOOLCHAIN`, no token rotate, no secrets, no rebook/RB-*, no G13/PH-406/PH-1206.** Full `cargo test-ci` = CI-authoritative; local fmt + clippy + check + targeted + `cargo test --lib --test-threads=1`; poolAI `enterprise` explicit only. No `enterprise` silently; no `ai_ml`/`raft_rpc` live claim unless wired+tested+OpenAPI.

**Current poolAI UI state:** `main`, `f4678fbc3` + this handoff. Non-enterprise read-only complete **UIX-4.1/UIX-4.2/UIX-6.1..6.7/UIX-7** + `renderKv` empty-state + read-only wording. `poolai-openapi-gap-audit` 0. `poolai-vision-sync` rev **507**. **UIX-8.1 partial** `f4678fbc3`: explicit `enterprise`, no-404 fallbacks, `cargo test --lib --features enterprise --test-threads=1` **872 passed/0 failed/1 ignored**; role-aware write nav remains. **Full poolAI interface not claimed.**

## Cleanup scan + performed cleanup

- S0 disk: S: ~14 GiB free; `cargo xtask disk` GSV; poolAI `scripts/check_target_disk.sh`.
- GSV `cargo xtask disk --clean`: removed `target/debug/{incremental,build,examples,tmp}`; **`target/live` kept**; GSV target **34 GiB → 5 GiB**; free **39 GiB**; `target/live` not killed; no `cargo clean`.
- poolAI `cargo clean` not run; poolAI `target/` ~10 GiB; no `target/live` poolAI; no `:8091` bring-up.
- Removed **untracked GSV `S:/rust/GSV/1`** junk (3.2 MB ASCII file list). Left untracked **`S:/rust/poolAI/data/poolai-8091.log`** untouched (`data/*`, not staged; policy-down; investigate before delete).
- `git diff --check`; `git status`; no `git add -A`; no mid-drain push.

## Ecosystem security scan

- No tracked `*.py`, `.env*`, `*.pem`, `*.key` in GSV/poolAI; no poolAI `comitmsg/*.txt`; no staged `data/*`, `.env*`, keys, secrets; no `git add -A`.
- No `git push --no-verify`; no `RUSTUP_TOOLCHAIN`; no `target/live` kill; no `:8091`; no tunnel; no User-scope MCP; no token echo; no `git push` from peers; no `PowerShell`; MSYS2 only.
- `cargo xtask products --state` + `--wiring`: **14 registered** + freebeat/platinoff unregistered; `wiring=ok` registered; `gsv-wgpu`/`mesh-node` no remote; **not claiming push**. GSV 0.249.0; poolAI 0.2.2.
- Keep-live canon: hub `:9999`, watchdog; `telenetis` down fail-open; `omniroute` policy-down; poolAI `:8091` policy-down; no `:8091` action. RAM warning **~0 GiB free**; full `test-ci` not local; close heavy apps / CI.
- **CI authoritative:** poolAI full `cargo test-ci` GitHub Actions; `K8S_OPENAPI_ENABLED_VERSION=1.28`, `CARGO_TARGET_DIR=/s/rust/poolAI/target`; no local `test-ci`.
- **No claim full security audit**; this is repository hygiene + policy scan, not pentest. `G13/PH-406/PH-1206`, `ECO-8.2`, `ECO-8.4`, `ECO-7.7`, token rotate, owner-gated remotes unchanged.

## Latest research + fixes applied

- `POOLAI_UI_UX_RESEARCH_2026-12-01.md`: no raw JSON, `renderKv`, no dead affordances, no silent `enterprise`, no `:8091`, UX-3 CI.
- `POOLAI_UI_EXISTING_FEATURES_PLAN_2026-12-01.md` + `POOLAI_UI_FULL_INTERFACE_2026-12-02.md`: UIX-6 read-only + UIX-8 full owner-gated.
- `GSV_ECOSYSTEM_SYMBIOSIS` + `PRODUCTS` + `STEADY_STATE_HANDOFF_2026-11-30` + `2026-11-28-standardization-and-plan-register`: global-first, no `git add -A`, no `:8091`, no `test-ci` local.
- **UIX-8.2 correction applied:** cannot write on read-only `/ui/jobs`; original wording conflicts UIX-6.1 + no-write-read-only. Correct target `/ui/admin/jobs` `enterprise` or separate write page; first `auth_middleware` + `write:jobs`/`write:all`, then auth/role-aware forms.
- **Rewards write parity cannot be claimed:** `src/network/api/rewards.rs` currently GET-only.
- **`raft_rpc` cannot be claimed:** `create_raft_rpc_routes` `#[cfg(feature="raft")]`, `Router`, not merged server-side; needs `Arc<RaidRaftNode>` + `raft` + contracts.
- **`ai_ml` honest:** `create_ai_ml_routes` under enterprise `/api/enterprise/ai-ml`, `enterprise+ml`; no disabled/live claim without contracts + OpenAPI.
- **`UIX-8.1` role-aware not complete:** no-404 + `enterprise` slice done; admin/write role-aware belongs UIX-8.7/8.2a/8.2b/8.3/8.4.

## Remaining poolAI UI drain tickets (GSV ids)

| Ticket | Scope | Gate |
|---|---|---|
| `t-1796180766533119100` **UIX-8.1** | `enterprise`, no-404, role-aware baseline; no-404 slice done `f4678fbc3` | `cargo fmt`, `clippy/check --features enterprise`, `cargo test --features enterprise`, OpenAPI |
| `t-1796180766698479600` **UIX-8.2** | original `/ui/jobs` wording **re-scoped** | no-op; use `t-1796215258651776700` + `t-1796215258787396400` |
| `t-1796215258651776700` **UIX-8.2a** | jobs write API `auth_middleware` + `write:jobs`/`write:all` — **done slice** (`RequireWriteJobs` extractor, OpenAPI security + 401/403, worker `POOLAI_WORKER_TOKEN`) | contracts, OpenAPI, no `:8091` |
| `t-1796215258787396400` **UIX-8.2b** | `/ui/admin/jobs` write-op parity, not `/ui/jobs` — **done slice** (role-aware create/schedule/lease/renew/patch via existing APIs) | `enterprise`, auth/role-aware UI, UI tests |
| `t-1796180766855139800` **UIX-8.3** | memory `POST /api/v1/memory/shards`, no invented APIs — **done slice** (`/ui/memory` register form, role-aware) | contracts, UI tests |
| `t-1796180767033906600` **UIX-8.4** | rewards write API first, then UI; not GET-only — **done slice** (`POST /rewards` `write:all` + `/ui/rewards` form + OpenAPI) | API + UI contracts, OpenAPI |
| `t-1796180767235951500` **UIX-8.5** | `ai_ml`, `enterprise+ml`, `/api/enterprise/ai-ml`, honest disabled/live — **done slice** (`/ui/admin/ai-ml`, no calls when `ml` off) | `cargo test --features enterprise,ml`, contracts, OpenAPI |
| `t-1796180767447010900` **UIX-8.6** | `raft_rpc`, `raft`, actual `Arc<RaidRaftNode>`, server merge | `cargo test-raft-ci`, contracts, no `:8091` |
| `t-1796180767650301600` **UIX-8.7** | role-aware nav + i18n EN/UK + a11y + no fake writes + no raw JSON + empty/error/loading — **done slice** (role-aware plain nav, memory/AI-ML EN/UK patch, aria-live/loading, dead-link gate) | UI tests |
| `t-1796180767839510000` **UIX-8.8** | full poolAI interface gate | `fmt`, `clippy`, `check`, `test-lib`, `test-ci` CI, OpenAPI, vision, UX-3 CI |
| UX-3 | real Pa11y/Playwright verdict | authorized CI; no local `:8091` policy-down bypass |
| `t-1796180767839510000` stop rule | no `Full poolAI interface` until UIX-8.1..8.8 done | no claim |

## Next session

Open GSV `docs/gsv/reports/POOLAI_UI_FULL_HANDOFF_2026-12-02.md` + this file; run S0; `git fetch`; read poolAI HANDOFF/NEXT/FM; `poolai-vision-sync --check`. Claim one unblocked poolAI UI ticket per GSV. **UIX-8.2a + 8.2b + 8.3 + 8.4 + 8.5 + 8.7 are done**; remaining **UIX-8.6** (`raft_rpc` needs `raft` server merge) and **UIX-8.8** (full gate, CI). Do not start `:8091`, `enterprise` silently, full local `test-ci`, owner-gated rows, `git add -A`, token rotate, no-verify, mid-drain push.
