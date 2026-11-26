//! The snapshot format (the mod's `perms::snapshot`, version 1) and how it is read from the LuckPerms tables.

use mysql::prelude::Queryable;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Serialize)]
pub struct Snapshot {
    pub version: u32,
    pub written: i64,
    pub groups: BTreeMap<String, Vec<Node>>,
    pub users: BTreeMap<String, User>,
}

#[derive(Serialize)]
pub struct User {
    pub name: String,
    pub primary_group: String,
    pub nodes: Vec<Node>,
}

#[derive(Serialize)]
pub struct Node {
    pub permission: String,
    pub value: bool,
    pub server: String,
    pub world: String,
    pub expiry: i64,
}

impl Snapshot {
    /// The groups and users as text: what changes when the database changes (not the time of writing).
    pub fn data(&self) -> String {
        serde_json::to_string(&(&self.groups, &self.users)).unwrap_or_default()
    }
}

type Row = (String, String, bool, String, String, i64);

fn node((_, permission, value, server, world, expiry): Row) -> Node {
    Node {
        permission,
        value,
        server,
        world,
        expiry,
    }
}

/// Reads every group and user of the LuckPerms tables named `<prefix>groups`, `<prefix>players`...
pub fn read(url: &str, prefix: &str) -> Result<Snapshot, String> {
    let pool = mysql::Pool::new(url).map_err(|e| e.to_string())?;
    let mut db = pool.get_conn().map_err(|e| e.to_string())?;
    let query = |db: &mut mysql::PooledConn, sql: String| -> Result<Vec<Row>, String> {
        db.query(sql).map_err(|e| e.to_string())
    };
    let columns = "permission, value, server, world, expiry";
    let mut groups: BTreeMap<String, Vec<Node>> = BTreeMap::new();
    let names: Vec<String> = db
        .query(format!("SELECT name FROM {prefix}groups"))
        .map_err(|e| e.to_string())?;
    for name in names {
        groups.entry(name).or_default();
    }
    for row in query(
        &mut db,
        format!("SELECT name, {columns} FROM {prefix}group_permissions"),
    )? {
        groups.entry(row.0.clone()).or_default().push(node(row));
    }
    let mut users: BTreeMap<String, User> = BTreeMap::new();
    let players: Vec<(String, String, String)> = db
        .query(format!("SELECT uuid, username, primary_group FROM {prefix}players"))
        .map_err(|e| e.to_string())?;
    for (uuid, name, primary_group) in players {
        users.insert(
            uuid,
            User {
                name,
                primary_group,
                nodes: Vec::new(),
            },
        );
    }
    for row in query(&mut db, format!("SELECT uuid, {columns} FROM {prefix}user_permissions"))? {
        if let Some(user) = users.get_mut(&row.0) {
            user.nodes.push(node(row));
        }
    }
    let written = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    Ok(Snapshot {
        version: 1,
        written,
        groups,
        users,
    })
}

/// Writes `text` to `out`: to `<out>.new` first, then in its place.
pub fn write(out: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let new = out.with_extension("json.new");
    std::fs::write(&new, text)?;
    std::fs::rename(&new, out)
}
