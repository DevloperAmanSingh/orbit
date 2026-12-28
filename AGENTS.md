# Orbit

Orbit is a local-first desktop app for running multiple AI bots. This repository
starts with project guidance. The architecture below is the intended design.

## Working agreements

- Never commit directly to `main`. Use one branch and one pull request per
  feature. Group related implementation, tests and documentation commits in
  that PR. Push follow-up commits to the same branch. Open a separate PR when
  the next change is independently reviewable. Leave merging to the maintainer.

- Read the relevant code and check `git status` before editing. Preserve unrelated work.
- Split each task into focused, independently reviewable commits as you go.
  Keep a behavior change and its regression tests together. Separate unrelated
  refactors, tooling changes and documentation.
- Use Conventional Commits in the form `type(scope): imperative summary`.
  Omit the scope for repository-wide changes. Use lowercase types and scopes.
  Choose a type that describes the change, such as `feat`, `fix`, `docs`,
  `test`, `refactor`, `chore`, `build` or `ci`.
- Stage only the intended paths. Review `git diff --cached` and run
  `git diff --cached --check` before each commit. Never commit credentials,
  personal conversations, local databases or build output.

Example commit subjects

- `chore: initialize the Bun workspace`
- `feat(desktop): show active bots in the sidebar`
- `fix(daemon): prevent duplicate submissions after reconnect`
- `test(storage): cover recovery after an interrupted write`

## Architecture

- **Desktop** — Use Rust and Rune for native views and interactions. Keep model
  calls and long-running jobs out of the UI process.
- **Daemon** — Use Bun and TypeScript for bot configuration, scheduling,
  permissions and tool execution. Keep the daemon independent of window lifetime.
- **Local IPC** — Define commands and events shared by both processes. Make
  reconnects restore the current session without resubmitting the last message.
- **Agent runtime** — Use Pi Durable for conversations and checkpoints. Verify
  the Bun SQLite adapter with a restart test before relying on recovery.
- **Storage** — Keep application data in SQLite and secrets in the OS keychain.
  Scope memory, tools and workspace access to the active bot. Enforce permissions
  in the daemon before executing a tool, including after a restart.

## Verification

Run checks appropriate to the changed component. Use the repository's scripts
when available. For Rust changes, check formatting and run the relevant Cargo
tests. For Bun changes, run the relevant Bun tests and type checks. For IPC
changes, exercise both sides, including reconnects. Report what passed and
what could not be verified. Do not claim a command exists until it is configured.
