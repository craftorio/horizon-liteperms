//! How a player's permission is found, as LuckPerms finds it: the nodes of the player and of every group they
//! inherit (through `group.<name>` nodes, the heavier group first), the player's own over a group's, a node of
//! another server, an other world or one that has ended left out; then the exact node, else the nearest
//! wildcard (`a.b.*`, `a.*`, `*`).

use super::snapshot::{Node, Snapshot};
use std::collections::{HashMap, HashSet};

/// Where nodes count: this server's name in the `server` context, and the time now.
#[derive(Clone, Debug)]
pub struct Context<'a> {
    pub server: &'a str,
    pub now: i64,
}

impl Node {
    fn counts(&self, cx: &Context) -> bool {
        (self.server == "global" || self.server == cx.server)
            && self.world == "global"
            && (self.expiry == 0 || self.expiry > cx.now)
    }
}

/// A group's weight (`weight.<n>`), 0 without one.
fn weight(nodes: &[Node], cx: &Context) -> i64 {
    nodes
        .iter()
        .filter(|n| n.value && n.counts(cx))
        .filter_map(|n| n.permission.strip_prefix("weight.")?.parse().ok())
        .max()
        .unwrap_or(0)
}

/// The groups `uuid` inherits, nearest first and the heavier first among the same distance; `default` when
/// they have none.
pub fn groups(snapshot: &Snapshot, uuid: &str, cx: &Context) -> Vec<String> {
    let user = snapshot.users.get(uuid);
    let direct = |nodes: &[Node]| -> Vec<String> {
        let mut names: Vec<String> = nodes
            .iter()
            .filter(|n| n.value && n.counts(cx))
            .filter_map(|n| n.permission.strip_prefix("group."))
            .map(str::to_owned)
            .collect();
        names.sort_by_key(|name| -weight(snapshot.groups.get(name).map_or(&[][..], Vec::as_slice), cx));
        names
    };
    let mut queue = user.map_or_else(Vec::new, |u| direct(&u.nodes));
    if queue.is_empty() {
        queue.push(user.map_or("default", |u| u.primary_group.as_str()).to_owned());
    }
    let (mut seen, mut order) = (HashSet::new(), Vec::new());
    while !queue.is_empty() {
        let mut next = Vec::new();
        for name in queue {
            if seen.insert(name.clone()) {
                next.extend(direct(snapshot.groups.get(&name).map_or(&[][..], Vec::as_slice)));
                order.push(name);
            }
        }
        queue = next;
    }
    order
}

/// The nodes that count for `uuid`, in the order they win: the player's own, then each inherited group's.
fn holders<'a>(snapshot: &'a Snapshot, uuid: &str, cx: &Context) -> Vec<&'a [Node]> {
    let own = snapshot.users.get(uuid).map_or(&[][..], |u| u.nodes.as_slice());
    let groups = groups(snapshot, uuid, cx)
        .into_iter()
        .map(|g| snapshot.groups.get(&g).map_or(&[][..], Vec::as_slice));
    std::iter::once(own).chain(groups).collect()
}

/// Every node `uuid` has, by permission (in lower case): the first holder's value wins.
pub fn flatten(snapshot: &Snapshot, uuid: &str, cx: &Context) -> HashMap<String, bool> {
    let mut map = HashMap::new();
    for nodes in holders(snapshot, uuid, cx) {
        for node in nodes.iter().filter(|n| n.counts(cx)) {
            map.entry(node.permission.to_lowercase()).or_insert(node.value);
        }
    }
    map
}

/// Whether `permission` is set in `map`: the exact node, else the nearest wildcard; None when nothing says.
pub fn check(map: &HashMap<String, bool>, permission: &str) -> Option<bool> {
    let permission = permission.to_lowercase();
    if let Some(value) = map.get(&permission) {
        return Some(*value);
    }
    let mut rest = permission.as_str();
    while let Some((head, _)) = rest.rsplit_once('.') {
        if let Some(value) = map.get(&format!("{head}.*")) {
            return Some(*value);
        }
        rest = head;
    }
    map.get("*").copied()
}

/// A meta value of `uuid` (`meta.<key>.<value>`): the first holder's that has one.
pub fn meta(snapshot: &Snapshot, uuid: &str, cx: &Context, key: &str) -> Option<String> {
    let prefix = format!("meta.{}.", key.to_lowercase());
    holders(snapshot, uuid, cx).into_iter().find_map(|nodes| {
        nodes
            .iter()
            .filter(|n| n.value && n.counts(cx))
            .find_map(|n| n.permission.strip_prefix(&prefix).map(str::to_owned))
    })
}
