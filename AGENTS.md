# AGENTS.md

LitePerms (`liteperms`): permissions for Horizon servers (Minecraft 26.3 in Rust, our fork `craftorio/horizon`),
read from the MySQL database of LuckPerms that the Craftorio Java servers use. It is a draft: it only reads.

## Layout

No Rust file is longer than 400 lines (`scripts/max-lines.sh`, part of `make check`).

- `src/perms/resolve.rs`: how a permission is found, as LuckPerms finds it. Pure code, tested in
  `src/perms/tests.rs` against `examples/snapshot.json`.
- `src/perms/snapshot.rs`: the snapshot format (version 1). `sync/src/snapshot.rs` writes the same format: change
  both together, and the version when the format changes.
- `src/perms/mod.rs`: the permissions in force and each player's worked-out nodes.
- `src/lib.rs`: the hooks (the settings, a look at the snapshot every few seconds) and the functions other mods
  call (`has_permission`, `permission`, `meta`, `groups`). They are the API: keep them stable.
- `src/config.rs`: `liteperms.toml`.
- `sync/`: `liteperms-sync`, its own Cargo project. It reads the LuckPerms tables and writes the snapshot when
  the data changed.

A Horizon mod is WebAssembly: it has no network and no database driver. This is why `liteperms-sync` exists.

## The LuckPerms database

The tables of LuckPerms are not ours: never change their layout, and read them as LuckPerms writes them
(`luckperms_*`, columns `permission, value, server, world, expiry, contexts`). Our database is `minecraft_lp`
(the Java servers' LuckPerms `config.yml` in the bundles repository names it). Test against it only by reading.
A test with a real snapshot: `LITEPERMS_SNAPSHOT=<file> cargo test real_snapshot -- --ignored --nocapture`.
A real snapshot holds the players' names: do not commit it, and delete it after the test.

## Building and shipping

As for `craftorio/horizon-carry`: the mod API is `../horizon/crates/horizon-mod-api`, the WebAssembly build is
made inside a Horizon checkout (`.github/workflows/release.yml`, or craftorio-launcher's `make horizon-mods`), and
a release is a tag `v<version>`. The package holds only `Cargo.toml`, `horizon-mod.toml` and `src/`.
It is a server mod (`side = "server"`): players do not need it, and the server does not compare it at join.

## Rules

- All documentation is in Simplified English (in the spirit of ASD-STE100): `AGENTS.md`, `README.md`, doc
  comments and comments in code, commit messages. Short sentences, one idea in each. Common words, and one word
  for one thing. Active voice. No idioms.
- Checks before finishing: `make check`. `make hooks` once per clone: `pre-commit` runs the checks,
  `commit-msg` rejects a `Co-authored-by` trailer.
- Commit only when asked. Never add `Co-Authored-By` (or any other AI attribution line) to commit messages.
