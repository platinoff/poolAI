# RS27-3 Rig sandbox verdict (poolAI)

**Date:** 2026-12-16  
**Ticket:** `t-1797457445968799300` (RS27-3)  
**Plan:** `S:/rust/GSV/docs/superpowers/plans/2026-12-16-rust-2027-standards-adaptation.md`  
**Status:** measured sandbox, **no production wiring**.

## What was built

A throwaway sandbox crate `crates/poolai-rig-sandbox` (workspace member, `publish = false`) that runs one local Rig agent with a scripted mock provider (no network, no real model, no HTTP features).

- Exact pins (Rig is 0.x): `rig-core = "=0.47.2"` (`default-features = false`, `features = ["test-utils"]`), `rig-agent = "=0.47.2"` (`features = ["test-utils"]`).
- Runtime: `tokio = "1.49"` (rt-multi-thread, macros), same major as poolAI.
- Sandbox code: `crates/poolai-rig-sandbox/src/main.rs` — `AgentBuilder` + `MockAddTool` + `MockCompletionModel::from_turns` (tool call then final text), `default_max_turns(4)`.

## Evidence (this box, 2026-12-16)

- `cargo check -p poolai-rig-sandbox` — **OK** (dev profile, `S:\rust\poolAI\target`).
- `cargo run -p poolai-rig-sandbox` — **OK**, output:

```text
output: The sum is 5.
usage: Usage { input_tokens: None, output_tokens: None, total_tokens: None, cached_input_tokens: None, cache_creation_input_tokens: None, tool_use_prompt_tokens: None, reasoning_tokens: None, cost: None, incomplete_tokens: true }
transcript messages: 4
```

The 4 transcript messages confirm the full agent loop executed locally: user prompt -> assistant tool_call(`add`, x=2,y=3) -> tool result (`5`) -> final assistant text. No provider/network was contacted.

## Comparison: Rig traits vs poolAI `ModelInterface` / manager

PoolAI has no `OmniRouter` symbol in `src/` (searched 2026-12-16). The actual in-tree abstraction is `ModelInterface` + `ModelManager` (`src/core/model_interface.rs`). The ticket names "OmniRouter" as the routing concept; this verdict compares Rig against the real poolAI abstraction.

| Dimension | poolAI `ModelInterface` / `ModelManager` | Rig (`rig-core` + `rig-agent`) |
|---|---|---|
| Shape | Single async trait: `process_request(ModelRequest) -> ModelResponse` plus lifecycle (`initialize/shutdown/health_check/get_state/get_metrics/clear_cache/get_statistics/update_config`). | Split roles: `CompletionModel`/provider client builds a model handle; `AgentBuilder` composes preamble + tools + turns; `AgentRunner` executes the multi-turn tool loop. |
| Tool calling | Not modeled in the trait (request is `input: String` + generation params; no tool schema/call/result). | First-class: `Tool` trait (`NAME`, `Args`, `Output`, `call`), tool server/registry, tool-call turns, typed/streaming paths. |
| Routing / multi-model | `ModelManager` holds named models and routes by name/registration (manager owns lifecycle). | Provider-agnostic model handle; routing/selection is above Rig (fits an external router). No built-in pool manager. |
| State/telemetry | Rich built-in `ModelMetrics`/`ModelState`/GPU+latency fields in the contract. | Usage/response metadata per completion; lifecycle/telemetry is host responsibility. |
| Maturity / risk | In-repo, stable surface owned by poolAI. | 0.x (`0.47.2` measured), API churn acknowledged upstream; exact pin required. |
| WASM / no_std | Native async trait, no WASM story in the trait. | `rig-agent` supports native + browser WASM (per crate docs); WASI not supported. |

## Verdict

- **Adopt idea, not the dependency (for now).** Rig's useful idea is the *separation of concerns*: a small tool trait + an agent loop that owns tool-call turns, decoupled from the model provider. poolAI's `ModelInterface` currently collapses "generate text" and lifecycle/telemetry into one trait and has no tool-call surface.
- **Do not wire Rig into production.** It is 0.x, adds a large transitive surface, and overlaps only partially with poolAI's needs (poolAI already owns model lifecycle/metrics and has its own manager). Wiring would force an API-churn dependency into the core path without a measured product gain.
- **Concrete follow-up (owner-gated, separate ticket if wanted):** if poolAI needs agentic tool calling, model a small in-repo `Tool`/tool-call request-response extension next to `ModelInterface` (or a parallel trait) inspired by Rig's shape, keeping poolAI's lifecycle/metrics contract. Re-evaluate Rig only if a real multi-provider agent feature lands and the pin churn is acceptable.

## Rollback

Delete `crates/poolai-rig-sandbox/` and remove its workspace member line from `Cargo.toml`. No production files touched.