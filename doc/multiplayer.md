# Multiplayer design

## Roadmap from co-op to a shared world

Keep client performance as the immediate priority. Record frame time, draw calls, memory and startup on the current solo farm before adding remote players. Use the same camera routes, device settings and visual references for online comparisons so player load can be measured independently of art changes.

| Milestone | Scope | Evidence required |
|---|---|---|
| Two-player farm | One authoritative farm, shared beds and inventory, reconnect and recovery | Two real clients can race for the same harvest without duplicating items, reconnect to the same farm state and preserve local saves |
| Four-player sessions | Bounded farms and encounters, replicated movement and effects | Measure client p95 and p99 frame time, server tick time, bandwidth per client and recovery under simulated latency and packet loss |
| Shared town pilot | One bounded social zone with independently hosted farms | Increase bot population in steps, include clustered arrivals and departures, and establish a population cap from frame time, tick time, memory and bandwidth |
| Connected regions | Multiple bounded zones with server-owned handoffs and persistent characters | Verify zone transfer, reconnect during handoff, failure recovery and item ownership before increasing realm capacity |

For shared zones, replicate nearby players and relevant objects through spatial interest management. Use bounded updates and interpolation for remote movement. Keep simulation and replication rates independent of client rendering. Profile the busiest camera view with remote characters and effects before raising population caps. Preserve local character detail and scenery quality through culling, batching and screen-space detail selection.

Use the existing client, server and recovery budgets in the [project plan](plan.md). Set shared-town population and per-client bandwidth budgets from the pilot results. Benchmark browser and native clients independently. Advance to connected regions after the pilot meets those budgets and demonstrates consistent persistence under load.

The endless tower is a planned expansion on top of these milestones: [breeding lab, gear cards and tower](tower-expansion.md).

## Farm co-op direction

The current farm is a single-player prototype. Its `Farm` resource owns crops, inventory, money, the day and interactions, while the browser saves a local snapshot. It does not yet synchronize players or resolve simultaneous actions.

The first co-op milestone should use one authoritative farm session with two players. Both clients can walk, tend the same beds and see the same harvest. The host or server validates each action and commits it once. Give each action a player ID and sequence number so retries do not duplicate a harvest or sale. Replicate the resulting plot and inventory changes, and send a complete snapshot to a joining or reconnecting player.

Agree the day transition explicitly when both players are present. Treat shop stock, money, breeding projects and decoration as shared farm state. Serialize authoritative snapshots through versioned saves. Keep local saves intact until a separate multiplayer save path and migration have been verified.

For Bevy-native networking, evaluate Lightyear 0.31 with the project's Bevy 0.20, including its browser transport and deployment requirements, before selecting it. The alternative below describes the earlier combat service and needs a separate compatibility assessment for farming. Do not bind the farm to that protocol until its current implementation and ownership model are verified.

Test two independent browser clients tending one bed, a simultaneous harvest, a disconnect and reconnect, and host save/reload. Measure bandwidth and server frame time under representative activity before adding prediction or larger player counts.

## First online version

BevyHorde connects to the existing Horde TypeScript game service over secure WebSockets. The service owns movement acceptance, collisions, damage, cooldowns, loot, inventory, progression, party membership, and durable saves. Keep accounts and characters in PostgreSQL and live combat state in the room owner process. Start with the room and party model already implemented in Horde.

A realm is the login destination shared by players. The existing game runs combat in bounded rooms, currently with parties up to four. A classic MMO-style shared town or connected world is a later gameplay milestone. It needs its own population caps, interest management, map transitions, zone ownership, reconnect rules, and load validation.

## Connection and play sequence

1. Choose the local, staging, or production endpoint from release configuration. Open one authenticated session using the existing protocol and validate protocol and content compatibility before entering a room.
2. List characters, create or select one, and join a solo or party room. Keep credentials and reconnect material out of logs and use OS-protected storage if persistent native sign-in is added. Verify browser and native WebSocket Origin behavior against the server. Make any protocol accommodation explicit and test both clients.
3. Translate sequenced movement and action intents into protocol messages. Present remote movement from interpolated snapshots. Reconcile predicted local movement against acknowledgments only once the needed authoritative state and sequence semantics are verified.
4. Apply inventory, health, and reward updates from the server. Use transient visuals for immediate feedback. On reconnect, reload the authoritative character and room view, clear obsolete transient state, and follow the server's room recovery rules.
5. Show actionable results for draining, room capacity, incompatible versions, lost connection, and failed authentication. Retry transient failures with bounded backoff and jitter. Prevent duplicate effects when retries or reconnects follow an uncertain action result.

The existing spec documents JSON messages over one WebSocket, a 60 Hz simulation, and 15 Hz snapshots. Use these as baselines and verify the current code before binding the Rust implementation. Use sanitized protocol fixtures for valid and error cases, including invalid messages and content mismatches. If compatibility requires adding fields or message versions, exercise mixed-version deployments before rollout. [Horde protocol](<H:/RO/horde/docs/multiplayer.md>) · [Scaling plan](<H:/RO/horde/docs/server-scaling.md>)

## Reliability and scaling

- Test two independent clients through login, party creation and join, combat, rewards, disconnect, reconnect, and save/reload. Repeat with current browser client interoperability if it remains supported.
- Use the same versioned map exports on server and client. Test sample walkable boundaries, slopes, and collision results against fixtures. Use isolated test accounts and storage.
- Keep message sizes, rates, and queues bounded. Verify authorization for every economy and character operation. Keep admin and metrics routes private.
- Scale when measured headroom or product scope requires it. Each room should have one worker owner. Use the existing gateway direction for party and reconnect routing, with persisted ownership and expiring claims so two workers cannot both write progression. Verify concurrent join, stale ownership, worker loss, and duplicate reward handling before introducing multiple workers.
- If shared zones are approved, design cross-zone handoffs and density limits separately. Verify spawn routing, friend presence, disconnected players, and recovery from a failed transfer before opening zones publicly.

See the [VPS runbook](vps.md) and [tracker](task.md).
