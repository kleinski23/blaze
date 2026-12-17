# VPS hosting and operations

A Linux VPS can host the first BevyHorde realm in the classic private-server operating model. Players point their clients at a realm domain. Run the existing TypeScript game service, PostgreSQL, and a TLS reverse proxy on a single staging VPS initially. Test with real combat connections before selecting production capacity or buying a long-term plan.

## First deployment

1. Inspect the current Horde service units, Caddyfile, deployment script, environment examples, and staging smoke script. Verify their behavior on the exact server revision being packaged. The initial operating default is systemd because Horde already supplies units. Use Compose only if that becomes the chosen deployment convention.
2. Provision a Linux staging host in a region near the first testers. Select an initial CPU and memory class from a comparable Linux benchmark. Restrict SSH to authorized operators and expose HTTPS plus HTTP where required for redirects or certificate issuance. Bind game, database, and detailed health/admin endpoints to loopback or private interfaces. Use distinct staging credentials and data.
3. Build a versioned server artifact and use a versioned release directory with a recorded predecessor. Configure Node and PostgreSQL versions supported by that revision. Provide database credentials and signing secrets through the service environment with restricted file permissions. Apply schema changes to the staging database and verify compatibility before rollout.
4. Point staging DNS at the VPS. Configure HTTPS/WSS through the proxy and serve the browser build on an approved web origin. Enable the configured trusted-proxy path and verify real client IP handling, forwarded-header spoof resistance, Origin handling for both clients, and limits for users sharing an address. Check the server's trusted-proxy requirements against the running implementation.
5. Start services, test liveness and admission separately, then perform the remote playtest with two clients. Restart the server and confirm expected persistence and reconnect behavior. Treat readiness at capacity as a signal to stop new admissions while preserving existing room routes.

[Horde deployment assets](<H:/RO/horde/deploy>) · [Caddy reverse proxy](https://caddyserver.com/docs/caddyfile/directives/reverse_proxy)

## Backups, monitoring, and incident response

- **Backups** — Begin staging with encrypted daily off-host PostgreSQL backups. Add continuous WAL archiving and verify the [release recovery objectives](plan.md#release-targets-and-budgets) before beta. Restore into an isolated database, verify character progression and inventory, and record data loss and recovery time. Back up deploy configuration separately from live credentials. [PostgreSQL backups](https://www.postgresql.org/docs/current/backup.html)
- **Monitoring** — Watch tick duration and lateness, event-loop delay, connections, rooms, disconnect/error rates, save latency, disk space, memory, and backup age. Record representative baselines before setting alert thresholds. Keep operational metrics and admin actions private.
- **Capacity** — Use the existing simulation benchmark for a starting estimate. Drive real WebSocket clients from another machine through login, solo and party combat, saves, and reconnect storms. Run a sustained soak with representative mob counts and staged increases. Set limits below the first point where the agreed frame or server tick, latency, and save budgets fail.
- **Updates** — Pause new admissions, keep existing rooms routed during the drain, allow saves to flush, deploy versioned server and content, smoke-test, and reopen. Confirm graceful termination behavior on Linux. If migration changes the schema, verify the previous server remains compatible or document the approved recovery procedure and expected data-loss window before release.
- **Incidents** — Close new admissions for overload or persistence failures, capture diagnostic metrics, and preserve the last recoverable backup. Use the tested rollback for application failures. For data recovery, verify the restore in isolation before switching the live service. Record the person responsible for release and recovery before launch.

## Growth

Start with one measured worker. If that host becomes CPU-bound, use multiple authoritative workers with deterministic room and reconnect routing. Separate the database when it materially improves recovery or capacity. Treat world zones, a separate login tier, and multiple regions as design and load milestones. VPS size and player limits remain open until the staging tests pass.

See the [multiplayer design](multiplayer.md) and [release gates](task.md).
