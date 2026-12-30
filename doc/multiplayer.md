# Multiplayer design

## Optional MMORPG expansion

Design proposal only. Blaze Valley stays playable offline. **Continue farm** opens the existing local save without an account or network check. **Play online** creates or resumes a separate farmer on a persistent server. Starting online never uploads a solo farm. If the server is unavailable, offer **Retry** and **Continue farm**. Keep items, coins and progression separate in both directions.

### A day in the valley

Start at your own farmhouse. Invite a friend to water the beds while you pick the first crop. Pack the harvest for a town order, then ride into town. At the noticeboard outside the market, see what other farms have delivered and what the town still needs. Meet up for a kickabout while the last deliveries come in. Return home to plan tomorrow’s planting.

The town order gives strangers a reason to cooperate without opening their farms to one another. For example, the football club needs produce for a match-day supper. Every farm can contribute part of the order. When it fills, the club sets out the supper and contributing farmers earn a commemorative shirt. A farmer who logs off can collect it on their next visit. No required daily streaks or exclusive crop upgrades.

### Who controls what

| Place | Proposed rules |
|---|---|
| Home farm | The owner controls invitations, spending, building, sales and ending the day. Crops advance on farm days. Time away costs no crops. |
| Invited farm | Helpers can plant, water and harvest using the host’s shared stock. Produce stays in the host’s barn. Helpers keep personal skill progress. Leaving or losing access returns them home. |
| Town | Farmers share public spaces and orders. Only owners can pledge their farm’s produce. The server accepts up to the remaining quantity and leaves any surplus in the barn. Town events run independently of farm days. |

Before advancing a farm day, ask connected helpers to agree. The owner can end the visit first. End visits when the owner disconnects, save committed changes and let everyone rejoin by invitation. On reconnect, show the server’s latest state before accepting new actions.

## First playable test

Build one private farm with one bed, a shared seed supply and a barn count. Use two fresh online farmers, one in the browser and one on desktop. Defer public matchmaking, chat, trading and town travel.

1. The owner invites a helper. Both see the same bed. A third farmer without an invitation cannot enter or change it.
2. The owner plants and the helper waters. Both agree to advance enough days for harvest. Verify one seed was spent.
3. Both pick at once. Drop the winning response and retry the action. Both see an empty bed and exactly one harvest in the barn.
4. Restart the session server and rejoin. Verify the same stock and bed state. Revoke the invitation and confirm the former helper cannot modify the farm.
5. Return to solo play on each device. Verify both original saves are unchanged.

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

### Expansion gates

Track implementation in [Phase 4](farm-performance-tasks.md#phase-4--co-op-and-shared-world-scaling). Each stage adds one player-facing goal alongside the performance checks above.

- **P4.1 · Private visits.** Pass the [first playable test](#first-playable-test) before expanding the farm simulation.
- **P4.2 · Four-person workdays.** Split a planting and harvest cycle among four farmers. Verify a disconnected helper cannot stall bedtime or spend the owner’s coins.
- **P4.3 · Town orders.** Open one market square. Test two farms delivering the final crate at once, a disconnect during delivery and repeat reward claims. Stock deductions, order progress and reward eligibility must agree after recovery. Require block, report and moderation tools before public access. Start with gestures and preset invitations.
- **P4.4 · Connected regions.** Add a second destination, such as a fishing lake. Travel there and back with a catch. Interrupt each crossing and verify one active farmer and one copy of the catch. Defer direct trading until ownership and dispute recovery are proven.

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
