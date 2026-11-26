# LitePerms

LitePerms gives a [Horizon](https://playhorizon.dev) server (Minecraft Java Edition 26.3 in Rust) the
permissions of a [LuckPerms](https://luckperms.net) database. It is inspired by LuckPerms, and it uses the same
MySQL (or MariaDB) database as the LuckPerms of your Java servers, with its tables as they are. So a player has
the same groups and permissions on all your servers.

**Status: a draft.** LitePerms reads the database. It does not change it yet: change permissions with LuckPerms
on a Java server, or with the LuckPerms web editor.

## How it works

LitePerms has two parts:

- **`liteperms-sync`** (in [`sync/`](sync)) runs next to the Horizon server. It reads the LuckPerms tables
  (`luckperms_groups`, `luckperms_players`, `luckperms_group_permissions`, `luckperms_user_permissions`) every
  few seconds. When they change, it writes a snapshot of them into the mod's data folder.
- **The `liteperms` mod** runs in the Horizon server. A Horizon mod is WebAssembly and has no network, so it
  cannot connect to a database itself: it reads the snapshot. It works out each player's permissions as
  LuckPerms does, and other mods ask it.

The snapshot is `horizon-mod-data/liteperms/snapshot.json` in the server folder.
[`examples/snapshot.json`](examples/snapshot.json) shows its format.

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

1. Run `liteperms-sync` next to the server with these variables:

   | Variable | Value |
   |---|---|
   | `LITEPERMS_MYSQL_URL` | `mysql://user:password@host:3306/database` of LuckPerms |
   | `LITEPERMS_OUT` | `<server folder>/horizon-mod-data/liteperms/snapshot.json` |
   | `LITEPERMS_TABLE_PREFIX` | the `table-prefix` of LuckPerms, `luckperms_` when not set |
   | `LITEPERMS_INTERVAL` | seconds between two reads, 10 when not set |

   `liteperms-sync --once` reads one time and stops.
2. Put `liteperms.hmod` into `horizon-mods/` of the server and turn it on with `mod.liteperms:true` in
   `horizon-mods.txt`. It is a server mod: players do not need it.
3. In `config/liteperms.toml`, set `server` to the name of this server in the LuckPerms `server` context
   (`horizon` when not set).

## Build

You need a checkout of `craftorio/horizon` next to this one, as `../horizon`. `make hooks` once, then
`make check`. A release is a tag `v<version>` (the version in `horizon-mod.toml`): the release workflow builds
`liteperms.hmod` and `liteperms-sync` for Linux and attaches them to the release.

## License

MIT, see [LICENSE](LICENSE). LitePerms is new code written in Rust. It does not use the code of LuckPerms.
