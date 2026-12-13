# ES-4 · async-raft → openraft: порівняння та рішення

**Status:** proposal для owner-рішення · **Date:** 2026-12-13 · **Ticket:** `t-1797154489145128900`
**Gate:** міграція — OWNER. Цей документ нічого не міняє в коді.

Джерела: локальний код (шляхи нижче), [docs.rs/openraft 0.10.2](https://docs.rs/openraft/0.10.2/openraft/)
(перевірено 2026-12-13), GSV-ресерч
[`S:/rust/GSV/docs/gsv/research/NEXT_SESSION_RESEARCH_2026-12-12.md`](../../../GSV/docs/gsv/research/NEXT_SESSION_RESEARCH_2026-12-12.md) §4 ES-4.

## 1. Поточний стан (async-raft 0.6.1)

`async-raft = 0.6.1` (optional, `Cargo.toml`), feature `raft = ["async-raft", "anyhow"]`.
Raft **вимкнений за замовчуванням** (`POOLAI_RAFT_ENABLED`, `RaftEnvConfig`), вузол і `/raft/*`
підключені в UIX-8.6 (`b31eb87dc`).

| Файл | LOC | Роль |
|---|---:|---|
| `src/raid/raft.rs` | 1524 | `RaftConfig`/`RaftEnvConfig`, `RaidRaftStorage` (JSON-файли), `RaftStorage` impl, `RaidRaftStateMachine` + `RaidRaftOperation/Response`, `RaidRaftNode` |
| `src/raid/raft_transport.rs` | 229 | `RaftNetwork` поверх HTTP (reqwest) до `/raft/{append-entries,vote,install-snapshot}` |
| `src/network/api/raft_rpc.rs` | 61 | вхідні axum-хендлери тих самих RPC |
| `tests/raft_integration.rs` | 1000 | інтеграційні сценарії вузла |
| `tests/raft_membership_log.rs` | 133 | PH-S21: відновлення membership з логу/снапшоту |
| `tests/raft_multi_node_harness.rs` | 148 | 2-node single-host harness |
| `tests/raft_wire_integration.rs` | 166 | HTTP wire RPC |
| **Разом** | **3261** | alias `cargo test-raft-ci` = wire + multi-node + membership |

Використаний API async-raft: `Config`/`ConfigBuilder`, `Raft::new(node_id, Arc<Config>,
Arc<Network>, Arc<Storage>)`, `initialize(HashSet<NodeId>)`, `client_write`, `append_entries`,
`vote`, `install_snapshot`, `metrics()` (`RaftMetrics{current_term, current_leader,
last_log_index}`), `RaftStorage` (13 методів), `RaftNetwork<D>` (3 методи), типи
`Entry/EntryPayload/MembershipConfig/HardState/InitialState/CurrentSnapshotData` + serde на wire.

Сховище: **один JSON-файл на весь лог** (`raft_log.json`) переписується на кожен
append/replicate/truncate; `raft_state.json` (HardState), `last_applied.json`,
`membership.json`, `snapshot_{id}.snap` + `_metadata`. Запис без temp+rename.

## 2. Що змінює openraft 0.10.2

API **офіційно нестабільний до 1.0** (це прямо написано на docs.rs). Головні відмінності:

| async-raft 0.6.1 | openraft 0.10.2 |
|---|---|
| `Raft<D, R, N, S>` — дженерік над типами | `RaftTypeConfig` (associated types) + `declare_raft_types!`; `NodeId`, `Node` (`BasicNode`/`NodeInfo`), `AsyncRuntime` |
| `RaftStorage<D, R>` — один трейт, 13 методів | розділені `RaftLogReader` / `RaftLogStorage` + `RaftStateMachine` + `RaftSnapshotBuilder` |
| `RaftNetwork<D>` — один об'єкт на кластер | `RaftNetworkFactory` + `RaftNetworkV2` (per-target append/install/vote/full-snapshot) |
| `HardState{current_term, voted_for}` | `Vote` (LogId + committed) окремо від логу; `LogId{term,index}` усюди замість голих index |
| `MembershipConfig` + `new_initial` | `Membership` (joint consensus вбудований) + `StoredMembership` |
| `initialize(HashSet<NodeId>)` | `Raft::new(...)` → `initialize(BTreeMap<NodeId, Node>)` |
| `RaftMetrics{current_term, current_leader, last_log_index}` | `RaftMetrics{vote, server_state, membership_config, current_leader, last_log_index, …}` |
| `CurrentSnapshotData<Snapshot>` | `SnapshotMeta` + `Snapshot`; `begin_receiving_snapshot()` / `install_snapshot` у state machine |
| `RaftError` | `StorageError`, `ClientWriteError`, `Fatal`/`Unreachable` контексти |

## 3. Оцінка порту (no code yet)

| Частина | Оцінка |
|---|---|
| `RaftTypeConfig` + conversion-типи (`LogId`, `Vote`, `StoredMembership`, `Entry`) | ~80–120 LOC |
| `RaftLogStorage` адаптер навколо наявного JSON-сховища | ~250–350 LOC |
| `RaftStateMachine` (apply → `RaidManager`, снапшоти, `last_applied`) | ~150–220 LOC |
| `RaftNetworkFactory` + `RaftNetworkV2` поверх наявного `HttpRaftTransport` | ~120–180 LOC |
| `RaidRaftNode` wrapper (`initialize`, metrics, RPC handlers) | ~120–180 LOC |
| `raft_rpc.rs` generic RPC-типи + serde wire | ~60–100 LOC |
| 4 тест-файли (3261 LOC разом з raft.rs) | ~400–600 LOC переписати |
| **Разом** | **~800–1200 LOC, 2–3 сесії (M–L)**, погодження API на кожному кроці |

Додатковий ризик: openraft pre-1.0 змінює API між 0.9 → 0.10; upgrade-guide існує, але кожне оновлення може вимагати ручного порту.

## 4. Що міграція НЕ вирішує

- **JSON-сховище**: перезапис усього логу на кожен запис і відсутність temp+rename атомарності лишаються незалежно від двигуна. Це окремий тікет навіть без міграції.
- **Auth `/raft/*`** — окремо (ES-5).
- Чи взагалі потрібен багатовузловий Raft поза single-node RAID — owner-питання.

## 5. Рекомендація

**Тримати async-raft замороженим зараз.** Raft вимкнений за замовчуванням, багатовузлового розгортання немає, наявна інтеграція протестована; перед-1.0 churn openraft коштуватиме більше, ніж ризик підтримки async-raft.

Тригери перегляду:
1. openraft випускає **1.0**;
2. з'являється реальне multi-node RAID-розгортання;
3. CVE/поломка в async-raft;
4. потрібні learner/joint-consensus.

Якщо owner хоче порт раніше: спершу **storage hardening** на async-raft (temp+rename, append-only лог), щоб міграція не тягнула старі дефекти.

## 6. Якщо owner обере міграцію (порядок)

1. Storage hardening + тести (окремий тікет).
2. `RaftTypeConfig` + `RaftLogStorage`/`RaftStateMachine` адаптери зі збереженням on-disk JSON (compat).
3. `RaftNetworkFactory`/`RaftNetworkV2`.
4. RPC wire + `raft_rpc.rs`.
5. Порт 4 тест-файлів → `cargo test-raft-ci` зелений → один commit/push.
