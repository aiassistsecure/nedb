// SPDX-License-Identifier: BUSL-1.1
use nedb_engine::Db;
use serde_json::json;
use std::{fs, sync::Arc};

#[test]
fn a_failed_object_sync_keeps_the_old_manifest_and_retry_publishes_the_write() {
    let dir = tempfile::tempdir().unwrap();
    let db = Db::open(dir.path(), None).unwrap();
    let first = db.put("docs", "x", json!({"v":1}), vec![], None, None).unwrap();
    db.try_flush_all().unwrap();
    let manifest = dir.path().join("MANIFEST");
    let before = fs::read(&manifest).unwrap();
    let second = db.put("docs", "x", json!({"v":2}), vec![], None, None).unwrap();
    let hash = &second.hash;
    let path = dir.path().join("objects").join(&hash[..2]).join(&hash[2..]);
    let unavailable = path.with_extension("withheld");
    fs::rename(&path, &unavailable).unwrap();
    assert!(db.try_flush_all().is_err());
    assert_eq!(fs::read(&manifest).unwrap(), before);
    fs::rename(unavailable, path).unwrap();
    db.try_flush_all().unwrap();
    assert_ne!(fs::read(&manifest).unwrap(), before);
    drop(db);
    let db = Db::open(dir.path(), None).unwrap();
    assert_eq!(db.get("docs","x").unwrap().hash, second.hash);
    assert_eq!(db.get_as_of("docs","x",first.seq).unwrap().hash, first.hash);
    assert!(db.verify().1.is_empty());
}

#[test]
fn concurrent_explicit_flushes_reopen_every_acknowledged_version() {
    let dir = tempfile::tempdir().unwrap();
    let db = Arc::new(Db::open(dir.path(),None).unwrap());
    let versions = std::thread::scope(|s| {
        let handles: Vec<_> = (0..4).map(|writer| {
            let db = Arc::clone(&db);
            s.spawn(move || {
                let id = format!("visit.{writer}");
                let mut saved = vec![];
                for rev in 0..6 {
                    let v = db.put("visits",&id,json!({"rev":rev}),vec![],None,None).unwrap();
                    db.try_flush_all().unwrap();
                    saved.push(v);
                }
                saved
            })
        }).collect();
        handles.into_iter().flat_map(|h| h.join().unwrap()).collect::<Vec<_>>()
    });
    drop(db);
    let reopened = Db::open(dir.path(),None).unwrap();
    for v in versions {
        assert_eq!(reopened.get_as_of("visits",&v.id,v.seq).unwrap().hash,v.hash);
    }
    assert!(reopened.verify().1.is_empty());
}
