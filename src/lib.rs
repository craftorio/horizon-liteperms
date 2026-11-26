//! LitePerms: permissions for Horizon servers, read from a LuckPerms database. `liteperms-sync` (in `sync/`)
//! writes a snapshot of the database into this mod's data folder; the mod reads it again when it changes, works
//! out each player's nodes as LuckPerms does (`perms::resolve`), and answers other mods through the functions
//! below. Status: a draft. It reads only: changes are made with LuckPerms on the other servers, or its web editor.

pub mod config;
pub mod perms;

use mod_api::{
    Config, ConfigKind, ConfigLoadingEvent, ConfigPath, ConfigReloadingEvent, ConsoleLevel, Hooks, HostSide,
    RegisterConfigsEvent, ServerHost, ServerTickEvent, ServerTickPhase,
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

/// The settings in force, the ticks until the next look at the snapshot, and its time when it was read.
struct State {
    settings: config::Settings,
    ticks: u32,
    read: Option<u64>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn log(host: &mut dyn ServerHost, line: &str) {
    let _ = host.messages().console_log(NAMESPACE, ConsoleLevel::Warn, line);
}

/// Reads the snapshot when its time changed since it was read.
fn look(host: &mut dyn ServerHost, state: &mut State) {
    let Ok(path) = ConfigPath::new(&state.settings.snapshot) else {
        return;
    };
    let files = host.data_files();
    let Ok(Some(stat)) = files.stat(&path) else { return };
    if state.read == Some(stat.modified_millis) {
        return;
    }
    state.read = Some(stat.modified_millis);
    let parsed = files
        .read(&path)
        .map_err(|e| format!("{e:?}"))
        .and_then(|bytes| perms::snapshot::Snapshot::parse(std::str::from_utf8(&bytes).map_err(|e| e.to_string())?));
    match parsed {
        Ok(snapshot) => perms::take(snapshot, &state.settings.server),
        Err(why) => log(
            host,
            &format!("{}: {why}; the permissions from before stay", state.settings.snapshot),
        ),
    }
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
        let mut guard = STATE.lock().unwrap_or_else(|p| p.into_inner());
        let state = guard.get_or_insert_with(|| State {
            settings: config::Settings::default(),
            ticks: 0,
            read: None,
        });
        if state.ticks > 0 {
            state.ticks -= 1;
            return;
        }
        state.ticks = state.settings.reload_seconds.max(1) * 20;
        look(host, state);
    }
}

fn take_settings(host: HostSide, mod_id: &str, text: &str) {
    if mod_id != NAMESPACE {
        return;
    }
    match config::Settings::parse(text) {
        Ok(settings) => {
            let mut guard = STATE.lock().unwrap_or_else(|p| p.into_inner());
            // a new snapshot file or server name: read again at the next tick
            *guard = Some(State {
                settings,
                ticks: 0,
                read: None,
            });
        }
        Err(why) => {
            if let HostSide::Server(host) = host {
                log(host, &format!("{}: {why}; the settings from before stay", config::FILE));
            }
        }
    }
}
