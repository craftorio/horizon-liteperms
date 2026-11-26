# Building the server engine with LitePerms

LitePerms is a native mod. It is built against the server SDK of the exact Horizon commit in `HORIZON_COMMIT`,
into a dedicated-server engine: Horizon's engine, unchanged, and `libcraftorio_liteperms.so` beside it. Horizon
publishes no SDK for our fork, so everything is built from the checkout. The build needs Linux, Rust 1.99.1, at
least 16 GB of memory (one crate of the game takes more than 8 GB to compile) and Minecraft 26.3's files.

It runs on the Horizon VM, in `/opt/horizon-build`:

| Path | What |
|---|---|
| `Dockerfile` | the tools image `horizon-native-tools`: Rust 1.99.1, Python, a JDK 25, the libraries of the Horizon launcher |
| `chain.sh` | the steps, each skipped when its result is there (see below) |
| `align-lock.py` | the mod's `Cargo.lock` from the game's: the mod's crates keep the game's versions |
| `src/horizon` | a checkout of `craftorio/horizon` (a shallow clone of the commit) |
| `src/liteperms` | this repository |
| `work/` | everything built, kept for the next build; `work/engine` is the result |
| `work/minecraft` | a Minecraft game folder with version 26.3 (from the owner's own copy) |
| `work/horizon/.local/minecraft/26.3` | the game files imported for Horizon, with the Linux libraries |

The steps of `chain.sh`:

1. the server SDK: `tools/prebuilt_game.py build --server`;
2. the game's programs: `horizon-client`, `horizon-ctl`, `horizon-prepare`, `horizon-server`, `cargo-horizon-mod`,
   and `horizon-wasm-std.wasm`;
3. the exporters: `horizon-prepare compile-exporters`, copied into the checkout's `exporters/`;
4. the Horizon launcher (`launcher/`, its own Cargo project);
5. the developer base: `horizon-launcher developer-install`, then `horizon-launcher prepare --minecraft`;
6. the mod: its copy without `[workspace]` and with the API from the SDK's folder, its `Cargo.lock` from the
   game's (`align-lock.py`), and `horizon-launcher native-build --server-output /work/engine`.

Run:

```sh
docker build -t horizon-native-tools .
docker run --rm -e CARGO_BUILD_JOBS=6 -v $PWD/work:/work -v $PWD/src:/src:ro \
  -v $PWD/chain.sh:/chain.sh:ro -v $PWD/align-lock.py:/align-lock.py:ro horizon-native-tools /chain.sh
```

The first build takes about an hour; after it, a change of the mod builds only the mod. Tested on 2026-11-27: a
test server on `work/engine` loaded the mod, and the mod read the LuckPerms database (15 groups, 863 players).

The Horizon dev server runs this engine since 2026-11-27: `/opt/horizon/engine` is a copy of `work/engine`, its
`docker-compose.yml` mounts it on `/opt/horizon/native`, and `data/server.toml` has
`[engine] path = "/opt/horizon/native/horizon-engine"`. LitePerms' settings are `data/config/liteperms.toml` (the
database URL with its password: kept on the VM only, mode 600). To ship a new build: copy `work/engine` to
`/opt/horizon/engine` and restart the server. The server image itself does not build this engine yet.
