//! A snapshot of a LuckPerms database: every group and every user with their nodes, as the LuckPerms tables keep
//! them. `db.rs` reads it from the database; `examples/snapshot.json` is one in JSON, for the tests.

use serde::Deserialize;
use std::collections::HashMap;

/// The format version this mod reads.
pub const VERSION: u32 = 1;

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Snapshot {
    pub version: u32,
    /// When it was written, in seconds since 1970.
    pub written: i64,
    /// The groups by name (`default`, `vip`).
    pub groups: HashMap<String, Vec<Node>>,
    /// The users by UUID with dashes (`luckperms_players.uuid`).
    pub users: HashMap<String, User>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct User {
    pub name: String,
    pub primary_group: String,
    pub nodes: Vec<Node>,
}

/// One row of `luckperms_user_permissions` or `luckperms_group_permissions`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Node {
    /// `essentials.home`, `group.vip`, `meta.home.max.5`, `prefix.100.&a[VIP]`, `weight.10`.
    pub permission: String,
    pub value: bool,
    /// The server the node is for: `global` for all.
    #[serde(default = "global")]
    pub server: String,
    /// The world the node is for: `global` for all.
    #[serde(default = "global")]
    pub world: String,
    /// When it ends, in seconds since 1970; 0 for never.
    #[serde(default)]
    pub expiry: i64,
}

fn global() -> String {
    "global".to_owned()
}

impl Snapshot {
    /// The groups and users as text: what changes when the database changes (not the time of reading).
    pub fn data(&self) -> String {
        let mut groups: Vec<_> = self.groups.iter().collect();
        groups.sort_by(|a, b| a.0.cmp(b.0));
        let mut users: Vec<_> = self.users.iter().collect();
        users.sort_by(|a, b| a.0.cmp(b.0));
        format!("{groups:?}{users:?}")
    }

    /// The snapshot in `text` (JSON). A version this mod does not know is refused.
    pub fn parse(text: &str) -> Result<Self, String> {
        let snapshot: Snapshot = mod_api::serde_json::from_str(text).map_err(|e| e.to_string())?;
        if snapshot.version != VERSION {
            return Err(format!(
                "snapshot version {}, this mod reads {VERSION}",
                snapshot.version
            ));
        }
        Ok(snapshot)
    }
}

/// The UUID with dashes, as LuckPerms keeps it: `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`.
pub fn dashed(uuid: u128) -> String {
    let h = format!("{uuid:032x}");
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..])
}
