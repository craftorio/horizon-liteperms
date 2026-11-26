//! Reads the LuckPerms tables of a MySQL (or MariaDB) database into a [`Snapshot`]: the tables as LuckPerms
//! writes them, read only.

use crate::perms::snapshot::{Node, Snapshot, User, VERSION};
use mysql::prelude::Queryable;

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

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// One connection to the database at `url` (`mysql://user:password@host:3306/database`).
pub fn connect(url: &str) -> Result<mysql::Conn, String> {
    let opts = mysql::Opts::from_url(url).map_err(err)?;
    mysql::Conn::new(opts).map_err(err)
}

/// Every group and user of the tables `<prefix>groups`, `<prefix>players`, `<prefix>group_permissions` and
/// `<prefix>user_permissions`.
pub fn read(db: &mut mysql::Conn, prefix: &str) -> Result<Snapshot, String> {
    let columns = "permission, value, server, world, expiry";
    let mut snapshot = Snapshot {
        version: VERSION,
        ..Snapshot::default()
    };
    let names: Vec<String> = db.query(format!("SELECT name FROM {prefix}groups")).map_err(err)?;
    for name in names {
        snapshot.groups.entry(name).or_default();
    }
    let rows: Vec<Row> = db
        .query(format!("SELECT name, {columns} FROM {prefix}group_permissions"))
        .map_err(err)?;
    for row in rows {
        snapshot.groups.entry(row.0.clone()).or_default().push(node(row));
    }
    let players: Vec<(String, String, String)> = db
        .query(format!("SELECT uuid, username, primary_group FROM {prefix}players"))
        .map_err(err)?;
    for (uuid, name, primary_group) in players {
        snapshot.users.insert(
            uuid,
            User {
                name,
                primary_group,
                nodes: Vec::new(),
            },
        );
    }
    let rows: Vec<Row> = db
        .query(format!("SELECT uuid, {columns} FROM {prefix}user_permissions"))
        .map_err(err)?;
    for row in rows {
        if let Some(user) = snapshot.users.get_mut(&row.0) {
            user.nodes.push(node(row));
        }
    }
    snapshot.written = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    Ok(snapshot)
}
