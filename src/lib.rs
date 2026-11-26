//! LitePerms: permissions for Horizon servers, read from a LuckPerms MySQL database. A native mod: a thread of
//! its own (`worker`) reads the LuckPerms tables every few seconds; the mod works out each player's permissions
//! as LuckPerms does (`perms::resolve`) and answers other mods through the functions below. Status: a draft. It
//! reads only: changes are made with LuckPerms on the other servers, or its web editor.

pub mod config;
pub mod db;
pub mod perms;
pub mod worker;

use mod_api::{
    Config, ConfigKind, ConfigLoadingEvent, ConfigReloadingEvent, ConsoleLevel, Hooks, HostSide, RegisterConfigsEvent,
    ServerHost, ServerTickEvent, ServerTickPhase,
};
use std::sync::Mutex;

pub const NAMESPACE: &str = "liteperms";

/// Whether `player` has `permission`. A node no group or player sets is false.
pub fn has_permission(player: u128, permission: &str) -> bool {
    perms::check(player, permission) == Some(true)
}

/// Whether `player` has `permission`: None when no node says, so the caller decides (an operator only, say).
pub fn permission(player: u128, permission: &str) -> Option<bool> {
    perms::check(player, permission)
}

/// A meta value of `player` (`meta.<key>.<value>`), as `lp group vip meta set home.max 5` sets it.
pub fn meta(player: u128, key: &str) -> Option<String> {
    perms::meta(player, key)
}

/// The groups of `player`, nearest first.
pub fn groups(player: u128) -> Vec<String> {
    perms::groups(player)
}

/// Ticks until the thread's news go to the server log again.
static TICKS: Mutex<u32> = Mutex::new(0);

fn log(host: &mut dyn ServerHost, line: &str) {
    let _ = host.messages().console_log(NAMESPACE, ConsoleLevel::Info, line);
}

#[derive(Default)]
pub struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event
            .configs
            .push(Config::new(NAMESPACE, ConfigKind::Server, config::DEFAULT).file(config::FILE));
    }

    fn config_loading(&self, host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        take_settings(host, &event.config.mod_id, &event.config.text);
    }

    fn config_reloading(&self, host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        take_settings(host, &event.config.mod_id, &event.config.text);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        let mut ticks = TICKS.lock().unwrap_or_else(|p| p.into_inner());
        if *ticks > 0 {
            *ticks -= 1;
            return;
        }
        *ticks = 100;
        for line in worker::news() {
            log(host, &line);
        }
    }
}

fn take_settings(host: HostSide, mod_id: &str, text: &str) {
    if mod_id != NAMESPACE {
        return;
    }
    match config::Settings::parse(text) {
        Ok(settings) if settings.mysql_url.is_empty() => {
            if let HostSide::Server(host) = host {
                log(
                    host,
                    &format!("{}: set mysql_url to read the LuckPerms database", config::FILE),
                );
            }
        }
        Ok(settings) => worker::configure(settings),
        Err(why) => {
            if let HostSide::Server(host) = host {
                log(host, &format!("{}: {why}; the settings from before stay", config::FILE));
            }
        }
    }
}
