#!/usr/bin/env python3
# SPDX-License-Identifier: BUSL-1.1
"""Public flush acknowledgments and retryable I/O failures."""
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from nedb import NEDB, _native


class DurableFlush(unittest.TestCase):
    def test_reference_flush_reports_io_failure_and_reopens(self):
        with tempfile.TemporaryDirectory() as directory:
            db = NEDB(directory)
            db.put("docs", "a", {"rev": 1})
            with patch("nedb.engine.os.fsync", side_effect=OSError("failed storage sync")):
                with self.assertRaises(OSError):
                    db.flush()
            db.flush()
            db.close()
            db = NEDB(directory)
            try:
                self.assertEqual(db.get("docs", "a")["rev"], 1)
                self.assertTrue(db.verify())
            finally:
                db.close()

    def test_native_flush_error_reaches_python_and_retry_preserves_history(self):
        env = {"NEDB_FLUSH_MS":"off", "NEDB_DAG_V3":"false", "NITRO_NEDB_HYDRATION":"false"}
        with tempfile.TemporaryDirectory() as directory, patch.dict(os.environ, env):
            root = Path(directory)
            db = _native.NedbCore.open(directory)
            first = json.loads(db.put("docs", "a", '{"rev":1}'))
            db.flush()
            before = (root / "MANIFEST").read_bytes()
            latest = json.loads(db.put("docs", "a", '{"rev":2}'))
            digest = latest["_hash"]
            obj = root / "objects" / digest[:2] / digest[2:]
            held = obj.with_suffix(".withheld")
            obj.rename(held)
            try:
                with self.assertRaises(OSError):
                    db.flush()
                self.assertEqual((root / "MANIFEST").read_bytes(), before)
            finally:
                held.rename(obj)
            db.flush()
            del db
            db = _native.NedbCore.open(directory)
            self.assertEqual(json.loads(db.get("docs","a",first["_seq"]))["rev"], 1)
            self.assertEqual(json.loads(db.get("docs","a"))["rev"], 2)
            self.assertTrue(db.verify())
            del db


if __name__ == "__main__":
    unittest.main()
