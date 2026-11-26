//! The resolver against `examples/snapshot.json`, at a time after every `expiry: 1` node ended.

use super::resolve::{Context, check, flatten, groups, meta};
use super::snapshot::{Snapshot, dashed};

fn snapshot() -> Snapshot {
    Snapshot::parse(include_str!("../../examples/snapshot.json")).unwrap()
}

const CX: Context = Context {
    server: "horizon",
    now: 1_795_700_000,
};
const STEVE: &str = "00000000-0000-0000-0000-000000000001";
const ALEX: &str = "00000000-0000-0000-0000-000000000002";
const ADMIN: &str = "00000000-0000-0000-0000-000000000003";

fn has(uuid: &str, permission: &str) -> Option<bool> {
    check(&flatten(&snapshot(), uuid, &CX), permission)
}

#[test]
fn groups_are_inherited_nearest_first() {
    let s = snapshot();
    assert_eq!(groups(&s, STEVE, &CX), ["default"]);
    // Alex's admin group has ended
    assert_eq!(groups(&s, ALEX, &CX), ["vip", "default"]);
    assert_eq!(groups(&s, ADMIN, &CX), ["admin", "vip", "default"]);
    // somebody the database does not know is in the default group
    assert_eq!(groups(&s, &dashed(99), &CX), ["default"]);
}

#[test]
fn the_player_s_own_node_wins_over_a_group_s() {
    assert_eq!(has(STEVE, "carry.pickup"), Some(true));
    assert_eq!(has(ALEX, "carry.pickup"), Some(false));
    assert_eq!(has(STEVE, "essentials.fly"), None);
}

#[test]
fn a_node_of_another_server_or_one_that_ended_does_not_count() {
    assert_eq!(has(ALEX, "essentials.fly"), Some(true));
    let elsewhere = Context {
        server: "vanillaworld",
        ..CX
    };
    // on vanillaworld the node has ended, and the horizon one is not for it
    assert_eq!(check(&flatten(&snapshot(), ALEX, &elsewhere), "essentials.fly"), None);
}

#[test]
fn the_nearest_wildcard_answers_and_case_does_not_matter() {
    assert_eq!(has(ADMIN, "anything.at.all"), Some(true));
    assert_eq!(has(ADMIN, "worldedit.wand"), Some(false));
    assert_eq!(has(ADMIN, "WorldEdit.Wand"), Some(false));
    assert_eq!(has(ADMIN, "nucleus.home.base"), Some(true));
}

#[test]
fn meta_comes_from_the_nearest_holder() {
    let s = snapshot();
    assert_eq!(meta(&s, STEVE, &CX, "home.max").as_deref(), Some("3"));
    assert_eq!(meta(&s, ALEX, &CX, "home.max").as_deref(), Some("5"));
    assert_eq!(meta(&s, STEVE, &CX, "nothing"), None);
}

#[test]
fn uuids_are_written_as_luckperms_writes_them() {
    assert_eq!(
        dashed(0x0123_4567_89ab_cdef_fedc_ba98_7654_3210),
        "01234567-89ab-cdef-fedc-ba9876543210"
    );
    assert!(Snapshot::parse(r#"{"version": 2, "written": 0, "groups": {}, "users": {}}"#).is_err());
}

/// The real database reads, and its players' groups and nodes work out (read only):
/// `LITEPERMS_MYSQL_URL=mysql://... cargo test real_database -- --ignored --nocapture`.
#[test]
#[ignore]
fn a_real_database_works_out() {
    let url = std::env::var("LITEPERMS_MYSQL_URL").expect("LITEPERMS_MYSQL_URL");
    let s = crate::db::read(&mut crate::db::connect(&url).unwrap(), "luckperms_").unwrap();
    let cx = Context {
        server: "horizon",
        now: i64::MAX / 2,
    };
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for uuid in s.users.keys() {
        *counts
            .entry(groups(&s, uuid, &cx).first().cloned().unwrap_or_default())
            .or_default() += 1;
        flatten(&s, uuid, &cx);
    }
    println!(
        "{} groups, {} users; nearest group: {counts:?}",
        s.groups.len(),
        s.users.len()
    );
}
