//! The mod's settings: `liteperms.toml` in the server's `config/`.

use serde::Deserialize;

pub const FILE: &str = "liteperms.toml";

pub const DEFAULT: &str = r#"# LitePerms: permissions read from a LuckPerms database. liteperms-sync writes the snapshot of the database
# into horizon-mod-data/liteperms/ of the server folder; this mod reads it again when it changes.

# This server's name in the LuckPerms `server` context: nodes for `global` and for this name count.
server = "horizon"
# The snapshot file in horizon-mod-data/liteperms/.
snapshot = "snapshot.json"
# How often the mod looks if the snapshot changed, in seconds.
reload_seconds = 5
"#;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Settings {
    pub server: String,
    pub snapshot: String,
    pub reload_seconds: u32,
}

impl Settings {
    pub fn parse(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|e: toml::de::Error| e.to_string())
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings::parse(DEFAULT).expect("the default settings parse")
    }
}
