//! The mod's settings: `liteperms.toml` in the server's `config/`.

use serde::Deserialize;

pub const FILE: &str = "liteperms.toml";

pub const DEFAULT: &str = r#"# LitePerms: the permissions of a LuckPerms database. The mod reads the LuckPerms tables every few seconds and
# never writes them.

# The LuckPerms database, as in the `data` section of the LuckPerms config: mysql://user:password@host:3306/database
mysql_url = ""
# The `table-prefix` of LuckPerms.
table_prefix = "luckperms_"
# This server's name in the LuckPerms `server` context: nodes for `global` and for this name count.
server = "horizon"
# How often the mod reads the database, in seconds.
interval_seconds = 10
"#;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Settings {
    pub mysql_url: String,
    pub table_prefix: String,
    pub server: String,
    pub interval_seconds: u32,
}

impl Settings {
    pub fn parse(text: &str) -> Result<Self, String> {
        let settings: Settings = toml::from_str(text).map_err(|e: toml::de::Error| e.to_string())?;
        if !settings
            .table_prefix
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err("table_prefix may hold only letters, digits and _".into());
        }
        Ok(settings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_parses_and_a_prefix_is_only_a_name() {
        let settings = Settings::parse(DEFAULT).unwrap();
        assert_eq!((settings.server.as_str(), settings.interval_seconds), ("horizon", 10));
        assert!(Settings::parse(&DEFAULT.replace("luckperms_", "x; DROP TABLE y")).is_err());
    }
}
