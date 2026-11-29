# AGENTS.md

LitePerms (`liteperms`): permissions for Horizon servers (Minecraft 26.3 in Rust, our fork `craftorio/horizon`),
read from the MySQL database of LuckPerms that the Craftorio Java servers use. It is a draft: it only reads.

## Layout

No Rust file is longer than 400 lines (`scripts/max-lines.sh`, part of `make check`).

- `src/perms/resolve.rs`: how a permission is found, as LuckPerms finds it. Pure code, tested in
  `src/perms/tests.rs` against `examples/snapshot.json`.
- `src/perms/snapshot.rs`: the groups and users as read from the database (and as JSON in
  `examples/snapshot.json`, for the tests).
- `src/perms/mod.rs`: the permissions in force and each player's worked-out nodes.
- `src/db.rs`: reads the LuckPerms tables. `src/worker.rs`: the thread that reads them every few seconds and
  gives the game's thread lines for the log; the game's thread never waits for the database.
- `src/lib.rs`: the hooks (the settings, the log) and the functions other mods call (`has_permission`,
  `permission`, `meta`, `groups`). They are the API: keep them stable.
- `src/config.rs`: `liteperms.toml` (the database URL, the table prefix, the server's name, the interval).

It is a native mod, not WebAssembly: a WebAssembly mod has no network, and this mod connects to MySQL.

## The LuckPerms database

The tables of LuckPerms are not ours: never change their layout, and read them as LuckPerms writes them
(`luckperms_*`, columns `permission, value, server, world, expiry, contexts`). Our database is `minecraft_lp`
(the Java servers' LuckPerms `config.yml` in the bundles repository names it). Test against it only by reading.
A test with the real database, read only: `LITEPERMS_MYSQL_URL=<url> cargo test real_database -- --ignored`.

## Building and shipping

A native mod is built against the server SDK of the exact Horizon commit in `horizon-mod.toml` (`[native] horizon`,
kept equal to `HORIZON_COMMIT` and to the server's `docker/26.3-horizon/HORIZON_COMMIT` of
`craftorio/docker-server`), into a dedicated-server engine. `craftorio/horizon-server` builds it (`scripts/build-engine.sh`) on the Horizon VM in
`/opt/horizon-build`, with the other native mods of the server, and deploys it. GitHub Actions only runs the checks (`check.yml`).

Two things a native build refuses, which the build's copy of the mod changes: `[workspace]` in `Cargo.toml`, and a
crate version that moves one of the game's (the mod's `Cargo.lock` is made from the game's, `build/align-lock.py` of `craftorio/horizon-server`).
Use the mod's own `serde_json`, not `mod_api::serde_json`: the SDK's copy of a crate is not the mod's copy, so a
type derived with the mod's `serde` does not work with the SDK's `serde_json`. It is a server mod
(`side = "server"`): players do not need it, and the server does not compare it at join.

## Rules

- All documentation is in Simplified English (in the spirit of ASD-STE100): `AGENTS.md`, `README.md`, doc
  comments and comments in code, commit messages. Short sentences, one idea in each. Common words, and one word
  for one thing. Active voice. No idioms.
- Checks before finishing: `make check`. `make hooks` once per clone: `pre-commit` runs the checks,
  `commit-msg` rejects a `Co-authored-by` trailer.
- Commit only when asked. Never add `Co-Authored-By` (or any other AI attribution line) to commit messages.

## Work by OpenSpec

Make changes through [OpenSpec](https://github.com/Fission-AI/OpenSpec) where you can (the owner's rule,
2026-11-27):

- A change of behaviour starts as an OpenSpec change in `openspec/changes/<change-id>/`: `proposal.md` (why, what,
  non-goals), `design.md` when the how needs a decision, `tasks.md`, and the spec deltas (`/opsx:propose`, or
  `openspec change` and the files by hand). Agree the proposal with the owner before the code.
- Do the work by its tasks (`/opsx:apply`), and tick each task when it is done.
- When the change is shipped, archive it (`/opsx:archive`): its spec deltas go into `openspec/specs/`, which says
  what the project does now.
- `openspec validate --strict` before a commit of a change.
- A small fix (a typo, a one-line bug, a version bump) needs no change.
- `openspec/` and `.claude/` (the `/opsx` commands, made by `openspec init --tools claude`) are committed; only
  `.claude/settings.local.json` stays local.

## Agents

`.claude/agents/` has the agents `researcher` (Sonnet), `spec-writer` and `coder` (Opus). They follow
`../craftorio-launcher/docs/agent-rules.md`; craftorio-launcher's `scripts/agents-sync.sh` keeps them the same everywhere.
