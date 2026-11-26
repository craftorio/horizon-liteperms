//! The background thread that reads the database: every few seconds, never on the game's thread, so a slow or
//! lost database never stops the game. When the data changed, the new permissions are taken at once; when the
//! database cannot be read, the permissions from before stay.

use crate::config::Settings;
use crate::perms;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

/// The settings for the thread, and the thread's news for the game's thread (lines for the server log).
struct Worker {
    settings: Sender<Settings>,
    news: Receiver<String>,
}

static WORKER: Mutex<Option<Worker>> = Mutex::new(None);

/// Gives the thread new settings; starts it the first time.
pub fn configure(settings: Settings) {
    let mut guard = WORKER.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(worker) = guard.as_ref()
        && worker.settings.send(settings.clone()).is_ok()
    {
        return;
    }
    let (to_thread, from_game) = channel();
    let (to_game, news) = channel();
    let _ = to_thread.send(settings);
    let spawned = std::thread::Builder::new()
        .name("liteperms".into())
        .spawn(move || run(&from_game, &to_game));
    if spawned.is_ok() {
        *guard = Some(Worker {
            settings: to_thread,
            news,
        });
    }
}

/// The lines the thread has for the server log since the last call.
pub fn news() -> Vec<String> {
    let guard = WORKER.lock().unwrap_or_else(|p| p.into_inner());
    guard.as_ref().map_or_else(Vec::new, |w| w.news.try_iter().collect())
}

fn run(settings: &Receiver<Settings>, news: &Sender<String>) {
    let Ok(mut now) = settings.recv() else { return };
    let mut db = None;
    let mut last = String::new();
    let mut failing = false;
    loop {
        if db.is_none() {
            db = crate::db::connect(&now.mysql_url)
                .map_err(|e| report(news, &mut failing, &format!("cannot connect: {e}")))
                .ok();
        }
        if let Some(conn) = db.as_mut() {
            match crate::db::read(conn, &now.table_prefix) {
                Ok(snapshot) => {
                    failing = false;
                    let data = snapshot.data();
                    if data != last {
                        let _ = news.send(format!(
                            "{} groups, {} players",
                            snapshot.groups.len(),
                            snapshot.users.len()
                        ));
                        perms::take(snapshot, &now.server);
                        last = data;
                    }
                }
                Err(e) => {
                    report(news, &mut failing, &format!("cannot read: {e}"));
                    db = None;
                }
            }
        }
        // new settings end the wait at once
        match settings.recv_timeout(Duration::from_secs(u64::from(now.interval_seconds.max(1)))) {
            Ok(new) => {
                if new.mysql_url != now.mysql_url {
                    db = None;
                }
                last.clear();
                now = new;
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// Says an error once until the database works again.
fn report(news: &Sender<String>, failing: &mut bool, line: &str) {
    if !*failing {
        let _ = news.send(format!("{line}; the permissions from before stay"));
    }
    *failing = true;
}
