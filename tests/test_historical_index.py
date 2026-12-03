"""Historical equality buckets, snapshot reconstruction, and tail replay."""
import tempfile
import unittest

from nedb.engine import NEDB


class HistoricalIndexTest(unittest.TestCase):
    def test_pre_checkpoint_history_is_readable_after_reopen(self):
        with tempfile.TemporaryDirectory() as path:
            db = NEDB(path)
            db.create_index("appts", "stylist")
            old = db.put("appts", "a", {"stylist": "staff-1"})["_seq"]
            db.put("appts", "a", {"stylist": "staff-2"})
            db.delete("appts", "a")
            gap = db.seq
            db.checkpoint()
            new = db.put("appts", "a", {"stylist": "staff-3"})["_seq"]
            db.close()
            db = NEDB(path)
            for seq, expected in [(old, ["staff-1"]), (gap, []), (new, [])]:
                rows = db.query(f'FROM appts AS OF {seq} WHERE stylist = "staff-1"')
                self.assertEqual([row["stylist"] for row in rows], expected)
            self.assertEqual(db.get("appts", "a", old)["stylist"], "staff-1")
            self.assertTrue(db.verify())
            db.close()


if __name__ == "__main__":
    unittest.main()
