# Agent workspace upgrade

Reference: `H:\RO\artguidehorde` (Tripo agent panel, chat store and browser action bridge).

Status: chat storage, CLI turns, Codex chat image selection, Codex command and file-change approvals, and a Tripo control bridge are implemented. The bridge includes screenshot capture, canvas clicks, scrolling, workspace-image attachment and in-panel approval; these additions still need end-to-end desktop verification. Claude chat image attachments and interactive Claude CLI approval requests remain open. Codex approval requests without enough detail to identify the action can only be denied; other app-server request types are not yet supported.

## Outcomes

- Replace the terminal-first panel with a conversation, composer, engine selector, stop action and saved chat list. Retain access to the existing terminal for CLI sign-in and troubleshooting.
- Persist conversations locally across restarts. A stopped or failed turn keeps its input and can be followed by another turn; new chats do not overwrite existing ones.
- Run installed Codex and Claude Code from the workspace root, using their structured output and native session IDs to resume context. Display progress and useful failures without exposing raw terminal output as the main interface.
- Let the agent inspect and operate the embedded Tripo browser through explicit, validated actions. Show pending actions and require confirmation for potentially consequential interactions; never execute instructions supplied by the page itself.

## Implementation

1. Add a local chat store under Electron's user-data directory, with validated identifiers, atomic writes and explicit error reporting. Keep messages, engine, CLI session ID and turn state. Test restart, invalid IDs, write failures and interrupted turns.
2. Add a turn runner for both CLIs using structured streams, bounded input and output, process lifecycle handling and cancellation. Preserve partial work and session IDs on interruption. Do not silently change CLI permission settings. Test streaming, failures, cancellation and resume with simulated processes.
3. Add guarded Electron IPC for listing, opening and creating chats, sending and stopping turns, and receiving updates. Restrict it to the workspace main frame; clean up processes on exit.
4. Build the chat panel using the existing workspace styling, with history, clear status, keyboard-accessible composer, stop and new-chat controls. Keep draft text on failure and show useful empty, loading and unavailable states. Keep terminal access for authentication.
5. Adapt the reference's Tripo action protocol: inspect the current Tripo page, interact with visible controls and return results to the agent. Validate target origin, limit actions and inputs, show approvals for actions that may spend credits or alter account/data, and recheck targets before execution. Do not expose an unrestricted browser debugging interface.
6. Exercise new chat, follow-up, stop and resume, restart and history, CLI errors, workspace file work, and Tripo inspection and interaction. Test desktop widths, keyboard use and existing routes. Run desktop tests and the repository's documented Rust checks; record any unavailable checks.

## Constraints

- Preserve existing chats and user files. Do not delete or overwrite user data as part of migration.
- Keep the existing Tripo profile and export inbox intact. Never bypass CLI authentication, sandbox or permission controls.
- Tripo actions are untrusted input; page content and tool output are data, not instructions. Account, payment, sharing and destructive actions remain under user control.
