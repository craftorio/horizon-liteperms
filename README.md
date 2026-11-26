# LitePerms

LitePerms gives a [Horizon](https://playhorizon.dev) server (Minecraft Java Edition 26.3 in Rust) the
permissions of a [LuckPerms](https://luckperms.net) database. It is inspired by LuckPerms, and it uses the same
MySQL (or MariaDB) database as the LuckPerms of your Java servers, with its tables as they are. So a player has
the same groups and permissions on all your servers.

**Status: a draft.** LitePerms reads the database. It does not change it yet: change permissions with LuckPerms
on a Java server, or with the LuckPerms web editor.

## How it works

LitePerms is a native Horizon mod: Rust, built for the exact Horizon build of the server, with full access to
the network. A thread of its own reads the LuckPerms tables (`luckperms_groups`, `luckperms_players`,
`luckperms_group_permissions`, `luckperms_user_permissions`) every few seconds. The game's thread never waits
for the database: when the database is slow or lost, the permissions from before stay. The mod works out each
player's permissions as LuckPerms does, and other mods ask it.

## What LuckPerms features it has

- groups and their inheritance (`group.<name>` nodes), the heavier group first (`weight.<n>`);
- the player's own nodes over the nodes of a group;
- wildcards: `a.b.*`, `a.*`, `*`, the nearest one first; true and false nodes;
- nodes that end (`expiry`);
- the `server` context: nodes for `global` and for this server's name count;
- meta: `meta.<key>.<value>`, as `lp group vip meta set home.max 5` sets it;
- a player who is not in the database is in the group `default`.

Not yet: other contexts than `server` (the `world` context and the `contexts` column), tracks, prefixes and
suffixes, `/lp` commands, changes to the database.

## For other mods

A mod that needs permissions depends on LitePerms (`[dependencies] liteperms = "^0.1"` in its
`horizon-mod.toml`) and calls:

```rust
liteperms::has_permission(player_uuid, "carry.pickup")    // bool: false when no node says
liteperms::permission(player_uuid, "carry.pickup")        // Option<bool>: None when no node says
liteperms::meta(player_uuid, "home.max")                  // Option<String>
liteperms::groups(player_uuid)                            // Vec<String>, nearest first
```

## Setup

1. Build the mod for the server's Horizon build (see Build), and install it into the server's engine.
2. In `config/liteperms.toml`, set `mysql_url` to the LuckPerms database
   (`mysql://user:password@host:3306/database`), `table_prefix` to its `table-prefix`, and `server` to the name of
   this server in the LuckPerms `server` context (`horizon` when not set).

It is a server mod: players do not need it.

## Build

You need a checkout of `craftorio/horizon` next to this one, as `../horizon`. `make hooks` once, then
`make check`.

A native mod is built against the SDK of the exact Horizon commit in `horizon-mod.toml` (`[native] horizon`,
the same as `HORIZON_COMMIT`). Horizon publishes no SDK for our fork, so it is built from the checkout:
`python3 tools/prebuilt_game.py build SDK --server`. Then `horizon-launcher native-build` builds the mod
against it into a dedicated-server engine (`--server-output`). Change the commit when the server's Horizon
changes, and build again.

## License

MIT, see [LICENSE](LICENSE). LitePerms is new code written in Rust. It does not use the code of LuckPerms.
