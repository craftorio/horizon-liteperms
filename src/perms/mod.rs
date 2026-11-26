//! The permissions in force: the last snapshot read, and each online player's nodes worked out from it once.

pub mod resolve;
pub mod snapshot;
#[cfg(test)]
mod tests;

use resolve::Context;
use snapshot::{Snapshot, dashed};
use std::collections::HashMap;
use std::sync::RwLock;

#[derive(Default)]
pub struct Perms {
    snapshot: Snapshot,
    /// This server's name in the `server` context.
    server: String,
    /// The worked-out nodes of a player, by UUID, until the next snapshot.
    users: HashMap<u128, HashMap<String, bool>>,
}

static PERMS: RwLock<Option<Perms>> = RwLock::new(None);

/// Takes a new snapshot: what was worked out from the old one is dropped.
pub fn take(snapshot: Snapshot, server: &str) {
    let perms = Perms {
        snapshot,
        server: server.to_owned(),
        users: HashMap::new(),
    };
    *PERMS.write().unwrap_or_else(|p| p.into_inner()) = Some(perms);
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// Whether `player` has `permission`; None when no node says (the caller decides: often an operator only).
pub fn check(player: u128, permission: &str) -> Option<bool> {
    let mut guard = PERMS.write().unwrap_or_else(|p| p.into_inner());
    let perms = guard.as_mut()?;
    let cx = Context {
        server: &perms.server,
        now: now(),
    };
    let map = perms
        .users
        .entry(player)
        .or_insert_with(|| resolve::flatten(&perms.snapshot, &dashed(player), &cx));
    resolve::check(map, permission)
}

/// A meta value of `player` (`meta.<key>.<value>`).
pub fn meta(player: u128, key: &str) -> Option<String> {
    let guard = PERMS.read().unwrap_or_else(|p| p.into_inner());
    let perms = guard.as_ref()?;
    resolve::meta(
        &perms.snapshot,
        &dashed(player),
        &Context {
            server: &perms.server,
            now: now(),
        },
        key,
    )
}

/// The groups `player` is in, nearest first.
pub fn groups(player: u128) -> Vec<String> {
    let guard = PERMS.read().unwrap_or_else(|p| p.into_inner());
    let Some(perms) = guard.as_ref() else { return Vec::new() };
    resolve::groups(
        &perms.snapshot,
        &dashed(player),
        &Context {
            server: &perms.server,
            now: now(),
        },
    )
}
