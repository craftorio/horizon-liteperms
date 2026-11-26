//! liteperms-sync: writes a snapshot of a LuckPerms database for the LitePerms mod of a Horizon server. It reads
//! the LuckPerms tables at `LITEPERMS_MYSQL_URL` every `LITEPERMS_INTERVAL` seconds and writes the snapshot to
//! `LITEPERMS_OUT` when it changed (to a new file first, then in place, so a reader never sees half a file).
//! It only reads the database.
//!
//!   LITEPERMS_MYSQL_URL=mysql://user:password@host:3306/minecraft_lp \
//!   LITEPERMS_OUT=/opt/craftorio/horizon-mod-data/liteperms/snapshot.json liteperms-sync

mod snapshot;

use std::time::Duration;

fn env(name: &str, default: Option<&str>) -> String {
    std::env::var(name)
        .ok()
        .or(default.map(str::to_owned))
        .unwrap_or_else(|| {
            eprintln!("liteperms-sync: {name} is not set");
            std::process::exit(2)
        })
}

fn main() {
    let url = env("LITEPERMS_MYSQL_URL", None);
    let out = std::path::PathBuf::from(env("LITEPERMS_OUT", None));
    let prefix = env("LITEPERMS_TABLE_PREFIX", Some("luckperms_"));
    let interval: u64 = env("LITEPERMS_INTERVAL", Some("10")).parse().unwrap_or(10);
    let once = std::env::args().any(|a| a == "--once");
    let mut last = String::new();
    loop {
        match snapshot::read(&url, &prefix) {
            // the same groups and users as last time: the file stays, and the mod reads nothing again
            Ok(snapshot) if snapshot.data() == last => {}
            Ok(snapshot) => match serde_json::to_string_pretty(&snapshot).map_err(|e| e.to_string()) {
                Ok(text) => match snapshot::write(&out, &text) {
                    Ok(()) => {
                        eprintln!(
                            "liteperms-sync: wrote {} ({} groups, {} users)",
                            out.display(),
                            snapshot.groups.len(),
                            snapshot.users.len()
                        );
                        last = snapshot.data();
                    }
                    Err(why) => eprintln!("liteperms-sync: {}: {why}", out.display()),
                },
                Err(why) => eprintln!("liteperms-sync: {why}"),
            },
            Err(why) => eprintln!("liteperms-sync: {why}"),
        }
        if once {
            return;
        }
        std::thread::sleep(Duration::from_secs(interval));
    }
}
