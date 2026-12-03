// SPDX-License-Identifier: BUSL-1.1

use nedb_engine::{nql, Db};
use serde_json::json;
use std::sync::Barrier;

#[test]
fn historical_index_keeps_fixed_snapshot_during_concurrent_updates() {
    let db = Db::in_memory();
    for i in 0..32 {
        db.put(
            "appointments",
            &format!("visit-{i:02}"),
            json!({"stylist": "dawn", "minute": i, "revision": 0}),
            vec![],
            None,
            None,
        )
        .unwrap();
    }
    db.create_sorted_index("appointments", "stylist");
    let at = db.seq.load(std::sync::atomic::Ordering::Acquire) - 1;
    let historical = format!(
        "FROM appointments AS OF {at} WHERE stylist = \"dawn\" ORDER BY minute LIMIT 5 OFFSET 3"
    );
    let round = Barrier::new(3);

    std::thread::scope(|scope| {
        for writer in 0..2 {
            let db = &db;
            let round = &round;
            scope.spawn(move || {
                for revision in 1..=8 {
                    round.wait();
                    for i in (writer..32).step_by(2) {
                        db.put(
                            "appointments",
                            &format!("visit-{i:02}"),
                            json!({"stylist": "eva", "minute": i, "revision": revision}),
                            vec![],
                            None,
                            None,
                        )
                        .unwrap();
                    }
                    round.wait();
                }
            });
        }

        for revision in 1..=8 {
            round.wait();
            let rows = nql::execute(&db, &historical).unwrap();
            assert_eq!(rows.len(), 5);
            for (row, i) in rows.iter().zip(3..8) {
                assert_eq!(row["_id"], format!("visit-{i:02}"));
                assert_eq!(row["revision"], 0);
            }
            round.wait();
            let live = db.get("appointments", "visit-03").unwrap();
            assert_eq!(live.data["revision"], revision);
        }
    });

    let (count, invalid) = db.verify();
    assert!(count >= 32 * 9);
    assert!(invalid.is_empty());
}
