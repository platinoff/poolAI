# Security Policy

PoolAI is a Rust-first AI mining pool management system. It is developed in
the open as part of the GSV ecosystem; this file is the honest security
posture, not marketing. Deeper design notes live in
[`docs/SECURITY.md`](docs/SECURITY.md) and
[`docs/security/SECRETS_MANAGEMENT.md`](docs/security/SECRETS_MANAGEMENT.md).

## Reporting a vulnerability

Please report privately via GitHub Security Advisories on
[platinoff/poolAI](https://github.com/platinoff/poolAI/security/advisories)
(preferred) or a minimal GitHub issue without exploit details. Do not include
real credentials or tokens in a report.

## Supported versions

Only the current `main` line (0.2.x) receives security fixes. There is no
LTS branch.

## ⚠️ Default build is development-only

This is the single most important fact about PoolAI's security posture:

- **Default Cargo features are empty.** Without `--features jwt`, auth tokens
  are unsigned dev tokens (base64 JSON, no signature) — anyone who can reach
  the port can present claims for any role. Without `--features https`, the
  server speaks plain HTTP.
- **The server binds `0.0.0.0:8080`** (override the port with
  `POOLAI_HTTP_PORT`), i.e. all interfaces, and a UDP discovery service runs
  alongside it.
- **A bootstrap admin account is seeded** on first start. Override its
  password with `POOLAI_BOOTSTRAP_ADMIN_PASSWORD`, and change all seeded
  passwords before any non-local use. Login responses flag
  `bootstrap_default_admin` while the default is still in place.
- **With `--features jwt`**, set `POOLAI_JWT_SECRET` to a long random value;
  otherwise a known development fallback secret is used. Rotation is
  supported via `POOLAI_JWT_SECRET_PREVIOUS` + `POOLAI_JWT_ROTATION_GRACE_SECS`.

**Production minimum:**

```bash
POOLAI_JWT_SECRET='<long random>' \
POOLAI_BOOTSTRAP_ADMIN_PASSWORD='<strong password>' \
cargo run --release --features jwt,https
```

…behind a firewall / reverse proxy, with TLS certificates configured
(see `config.https.example.toml`). If HTTPS is enabled but the TLS policy or
certificates are invalid, the server **fails closed** (exits) instead of
downgrading to plain HTTP; the old fallback is available only as an explicit
opt-in, `POOLAI_TLS_ALLOW_HTTP_FALLBACK=1`, and logs an insecure-mode warning.

## Supply-chain gate (cargo-deny)

`deny.toml` is checked per graph by the `deny` step of `cargo gate`:
`cargo deny --target <triple> check licenses bans advisories` for both
`x86_64-pc-windows-gnu` and `x86_64-unknown-linux-gnu`, hard gate, no
ignores. Update 2026-12-28 (T8): `advisories.unmaintained = "all"` and
`unsound = "all"` are pinned explicitly, because cargo-deny 0.22.0
narrowed the `unmaintained` default from `all` to `workspace` and added
`unsound` defaulting to `workspace` — relying on defaults would
silently stop reporting transitive findings. Tool pin: cargo-deny
0.22.3 (`cargo install cargo-deny --version 0.22.3 --locked`); the gate
prints the installed version against the pin and warns on mismatch.
Measured with 0.22.3 before and after the pin: `advisories ok, bans ok,
licenses ok` on both graphs (duplicate-version warnings only); the pin
opened no new findings and no ignores were added.

## Known limitations (audit, 2026-12-18)

An internal audit of the `linux-port` branch (HEAD `fc01113`) found the
following. Items are ordered by severity; none are secret — they are visible
in the source and tracked here so deployments can compensate.

1. **Unauthenticated API surface.** There is no global auth middleware on
   `/api/v1`; authentication/authorization is applied per route. Several
   route groups (grid, virtual-nodes, discovery, topology, memory, ops,
   ai-ml) currently take no auth claims at all, and `/metrics`
   (feature `prometheus`) is unauthenticated. Treat network reachability as
   the trust boundary until per-route auth coverage is complete: do not
   expose the port to untrusted networks. A blanket global middleware was
   deliberately not added in the 2026-12-18 band: it would break the
   public UI shell, login/refresh, health and discovery flows; the band
   instead closed `/raft/*` (item 2), passwords (3) and TLS fallback (4).
   Per-route write-auth coverage (jobs/rewards pattern: `RequireWriteJobs`
   / `RequireWriteAll` extractors) remains the owner-paced follow-up.
2. **Raft RPC (`/raft/*`) authentication is opt-in.** It is mounted only when
   the `raft` feature is built *and* a Raft node is attached at startup
   (`POOLAI_RAFT_ENABLED=1`, off by default). Since the 2026-12-18 security
   band, setting `POOLAI_RAFT_SECRET` (same long random value on every
   member) requires header `x-poolai-raft-secret` on every Raft RPC
   (constant-time compare, `401` otherwise; outbound transport sends it).
   Unset keeps the dev/trusted-LAN behaviour and logs a loud startup
   warning — set the secret or keep the port on a trusted cluster network.
3. **Password storage is salted PBKDF2-HMAC-SHA256** (210k iterations,
   16-byte random salt, constant-time compare) in an in-memory user store
   since the 2026-12-18 security band, built only from crates already in
   the tree (`hmac`/`sha2`/`rand`). Legacy unsalted `sha256$…` and
   plaintext records still verify once and are upgraded to PBKDF2 on
   successful login. Remaining owner-gated hardening: a memory-hard KDF
   (argon2 — new dependency, versioned prefix makes it verify-and-rehash)
   and a persistent user store.
4. **TLS downgrade fallback is closed by default** (see above):
   certificate/policy errors exit the process; plain-HTTP fallback needs
   explicit `POOLAI_TLS_ALLOW_HTTP_FALLBACK=1`.
5. **Rate limiting exists as a module but is not wired** into the HTTP
   router; login and API endpoints have no built-in throttling. Put a
   rate-limiting proxy in front for anything beyond a trusted LAN.
6. ~~**`chrono` is unmaintained** (RUSTSEC-2026-0543)~~ Migrated to
   `jiff` and removed as a direct dependency 2026-12-20; it remains in
   `Cargo.lock` only transitively behind optional deps, outside the
   default graphs the deny gate checks.
7. ~~**No `deny.toml` / CI advisory gate yet.**~~ Done: `deny.toml` +
   per-graph gate step (see Supply-chain gate above).
8. **`unwrap`/`expect` in production code:** ~59 `unwrap` + ~267 `expect`
   outside test modules, most of them Prometheus metric registration
   (fail-fast at startup). Handler-reachable panics are the residual risk;
   the codebase canon is `AppError` + `?`.
9. **`unsafe` is minimal:** 5 blocks, all Windows Job Object FFI in
   `src/vm/resources/windows.rs`. No `unsafe fn/impl/trait` in `src/`.

### What the audit did *not* find

- No tracked `.env`, `*.pem`, `*.key`, or credential files; pattern scan of
  all 1,464 tracked files found no AWS/GitHub/Slack/OpenAI-style tokens and
  no JWT literals. The only `PRIVATE KEY` blocks are clearly-marked test
  fixtures in cloud integration tests.
- Security headers middleware is applied to all responses.
- JWT validation (feature `jwt`) checks signature + expiry and supports
  secret rotation with a grace window.

## Hardening checklist for operators

- [ ] Build with `--features jwt,https`; set `POOLAI_JWT_SECRET` (long, random).
- [ ] Set `POOLAI_BOOTSTRAP_ADMIN_PASSWORD`; rotate seeded operator/viewer users.
- [ ] Firewall port 8080 (and UDP discovery) to trusted hosts only; reverse
      proxy with rate limiting + TLS if exposed further.
- [ ] Confirm the startup log reports HTTPS; never set
      `POOLAI_TLS_ALLOW_HTTP_FALLBACK` outside local dev.
- [ ] Leave `POOLAI_RAFT_ENABLED` unset unless you run a trusted cluster;
      if enabled, set `POOLAI_RAFT_SECRET` on every member.
- [ ] Keep `Cargo.lock` current; run `cargo deny check advisories` in CI.

## Scope note

PoolAI is the genetic parent of the GSV ecosystem (separate product, own
repository). Security canon shared with the hub lives in the GSV repo;
product-specific posture is this file.

**T3 update — 2026-12-29:** `.config/nextest.toml` pins
`nextest-version = "0.9.150"`, the security floor for cargo-nextest
(RUSTSEC-2026-0412 / GHSA-vc25-qg58-w57c: 0.9.125..=0.9.149 allow
arbitrary code execution via a malicious portable recording under the
experimental record feature; fixed in 0.9.150). Older nextest refuses
to run in this repo (exit 92). The floor only moves up. sccache, if
used, must be 0.23.0+ (GHSA-cq5h-xgh7-v798 / GHSA-gr75-9mh4-3p26,
sccache-dist path traversal, fixed in 0.23.0; dist not enabled before
upgrade); sccache is not installed or configured by this repo.
