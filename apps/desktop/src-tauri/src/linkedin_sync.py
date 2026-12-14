#!/usr/bin/env python3
"""Write one LinkedIn weekly aggregate sidecar. Stdlib only. No network.

Orca (or you) passes numbers you already read. This process does not scrape,
log in, or open a socket.

  python3 linkedin_sync.py --date YYYY-MM-DD
      [--impressions N] [--views N] [--searches N] [--connections N]
      [--dir SUPPORT_DIR]

--date is the Australia/Brisbane observation day (UTC+10, no DST).
The row key is the Monday of that week.
--impressions, --views, and --searches are 7-day totals only.
--connections is a point-in-time snapshot, not a 7-day total.
Omit a flag to leave that metric null (missing). Pass 0 to store zero.
A later or same observation can correct provided fields.
An earlier observation for that Monday is refused and the file is left as-is.
Output is linkedin-weekly.json next to career-tools.json, mode 600, atomic replace.

Exit 0 on write, 2 on bad input, 3 when the observation is older than the stored one.
"""

from __future__ import annotations

import argparse
import json
import os
import sys
import tempfile
from datetime import date, datetime, timedelta, timezone
from pathlib import Path

BRISBANE = timezone(timedelta(hours=10))
METRICS = ("impressions", "views", "searches", "connections")


def support_dir() -> Path:
    home = os.environ.get("HOME")
    if not home:
        raise SystemExit(2)
    return Path(home) / "Library" / "Application Support" / "learnforge"


def parse_day(text: str) -> date:
    try:
        day = date.fromisoformat(text)
    except ValueError:
        raise SystemExit(2)
    if day.year < 1970 or day.year > 2100 or day.isoformat() != text:
        raise SystemExit(2)
    return day


def monday_of(day: date) -> date:
    return day - timedelta(days=day.weekday())


def now_brisbane() -> datetime:
    raw = os.environ.get("LINKEDIN_SYNC_NOW")
    if raw:
        try:
            stamp = int(raw)
        except ValueError:
            raise SystemExit(2)
        return datetime.fromtimestamp(stamp, tz=timezone.utc).astimezone(BRISBANE)
    return datetime.now(BRISBANE)


def count_arg(text: str) -> int:
    if text.startswith("+") or not text.isdigit():
        raise argparse.ArgumentTypeError("count")
    value = int(text)
    if value > 10_000_000:
        raise argparse.ArgumentTypeError("count")
    return value


def load_weeks(path: Path) -> list[dict]:
    if not path.exists():
        return []
    try:
        body = json.loads(path.read_text(encoding="utf-8"))
        weeks = body["weeks"]
        if not isinstance(weeks, list):
            raise ValueError("weeks")
    except (OSError, ValueError, KeyError, TypeError, json.JSONDecodeError):
        raise SystemExit(2)
    return weeks


def clean_row(row: dict) -> dict | None:
    if not isinstance(row, dict):
        return None
    try:
        start = parse_day(str(row["week_start"]))
        observed = parse_day(str(row["observed_on"]))
    except SystemExit:
        return None
    if monday_of(observed) != start or start.weekday() != 0:
        return None
    cleaned = {
        "week_start": start.isoformat(),
        "observed_on": observed.isoformat(),
        "recorded_at": str(row.get("recorded_at") or ""),
    }
    for name in METRICS:
        value = row.get(name, None)
        if value is None:
            cleaned[name] = None
        elif isinstance(value, bool) or not isinstance(value, int) or value < 0 or value > 10_000_000:
            return None
        else:
            cleaned[name] = value
    present = [cleaned[name] is not None for name in METRICS]
    cleaned["status"] = "complete" if all(present) else "partial"
    cleaned["window"] = "7d"
    cleaned["connections_kind"] = "snapshot"
    return cleaned


def dedup(weeks: list[dict]) -> list[dict]:
    by_monday: dict[str, dict] = {}
    for row in weeks:
        cleaned = clean_row(row)
        if cleaned is None:
            raise SystemExit(2)
        key = cleaned["week_start"]
        current = by_monday.get(key)
        if current is None or (cleaned["observed_on"], cleaned["recorded_at"]) >= (
            current["observed_on"],
            current["recorded_at"],
        ):
            by_monday[key] = cleaned
    return [by_monday[key] for key in sorted(by_monday)]


def apply(weeks: list[dict], observed: date, provided: dict[str, int], recorded_at: str) -> list[dict]:
    start = monday_of(observed)
    key = start.isoformat()
    existing = next((row for row in weeks if row["week_start"] == key), None)
    if existing is not None and existing["observed_on"] > observed.isoformat():
        raise SystemExit(3)
    base = {name: None for name in METRICS}
    if existing is not None:
        base.update({name: existing[name] for name in METRICS})
    base.update(provided)
    row = clean_row(
        {
            "week_start": key,
            "observed_on": observed.isoformat(),
            "recorded_at": recorded_at,
            **base,
        }
    )
    if row is None:
        raise SystemExit(2)
    rest = [item for item in weeks if item["week_start"] != key]
    rest.append(row)
    rest.sort(key=lambda item: item["week_start"])
    return rest


def atomic_write(path: Path, weeks: list[dict]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    payload = json.dumps({"weeks": weeks}, indent=2) + "\n"
    fd, tmp_name = tempfile.mkstemp(prefix=".linkedin-weekly-", dir=path.parent)
    tmp = Path(tmp_name)
    try:
        os.write(fd, payload.encode("utf-8"))
        os.fsync(fd)
        os.chmod(fd, 0o600)
    finally:
        os.close(fd)
    os.chmod(tmp, 0o600)
    os.replace(tmp, path)
    os.chmod(path, 0o600)


def run(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(add_help=True)
    parser.add_argument("--date", required=True)
    parser.add_argument("--impressions", type=count_arg)
    parser.add_argument("--views", type=count_arg)
    parser.add_argument("--searches", type=count_arg)
    parser.add_argument("--connections", type=count_arg)
    parser.add_argument("--dir")
    args = parser.parse_args(argv)
    observed = parse_day(args.date)
    provided = {
        name: getattr(args, name)
        for name in METRICS
        if getattr(args, name) is not None
    }
    folder = Path(args.dir) if args.dir else support_dir()
    path = folder / "linkedin-weekly.json"
    weeks = dedup(load_weeks(path))
    recorded = now_brisbane().isoformat(timespec="seconds")
    weeks = apply(weeks, observed, provided, recorded)
    atomic_write(path, weeks)
    saved = next(row for row in weeks if row["week_start"] == monday_of(observed).isoformat())
    json.dump(
        {
            "week_start": saved["week_start"],
            "observed_on": saved["observed_on"],
            "status": saved["status"],
            "window": "7d",
            "connections_kind": "snapshot",
        },
        sys.stdout,
    )
    sys.stdout.write("\n")
    return 0


def self_test() -> int:
    import stat
    import unittest

    class SyncTests(unittest.TestCase):
        def test_partial_zero_correction_stale_and_mode(self) -> None:
            with tempfile.TemporaryDirectory() as raw:
                folder = Path(raw)
                os.environ["LINKEDIN_SYNC_NOW"] = "1765584000"  # 2025-12-13 00:00 +10
                self.assertEqual(
                    run(
                        [
                            "--date",
                            "2026-12-09",
                            "--impressions",
                            "12",
                            "--connections",
                            "0",
                            "--dir",
                            str(folder),
                        ]
                    ),
                    0,
                )
                path = folder / "linkedin-weekly.json"
                self.assertEqual(stat.S_IMODE(path.stat().st_mode), 0o600)
                body = json.loads(path.read_text())
                self.assertEqual(len(body["weeks"]), 1)
                row = body["weeks"][0]
                self.assertEqual(row["week_start"], "2026-12-07")
                self.assertEqual(row["impressions"], 12)
                self.assertIsNone(row["views"])
                self.assertIsNone(row["searches"])
                self.assertEqual(row["connections"], 0)
                self.assertEqual(row["status"], "partial")
                self.assertEqual(row["window"], "7d")
                self.assertEqual(row["connections_kind"], "snapshot")
                before = path.read_text()
                with self.assertRaises(SystemExit) as stale:
                    run(
                        [
                            "--date",
                            "2026-12-08",
                            "--views",
                            "9",
                            "--dir",
                            str(folder),
                        ]
                    )
                self.assertEqual(stale.exception.code, 3)
                self.assertEqual(path.read_text(), before)
                os.environ["LINKEDIN_SYNC_NOW"] = "1765670400"
                run(
                    [
                        "--date",
                        "2026-12-11",
                        "--views",
                        "4",
                        "--searches",
                        "0",
                        "--dir",
                        str(folder),
                    ]
                )
                fixed = json.loads(path.read_text())["weeks"]
                self.assertEqual(len(fixed), 1)
                self.assertEqual(fixed[0]["impressions"], 12)
                self.assertEqual(fixed[0]["views"], 4)
                self.assertEqual(fixed[0]["searches"], 0)
                self.assertEqual(fixed[0]["connections"], 0)
                self.assertEqual(fixed[0]["status"], "complete")
                self.assertEqual(fixed[0]["observed_on"], "2026-12-11")

    suite = unittest.defaultTestLoader.loadTestsFromTestCase(SyncTests)
    result = unittest.TextTestRunner(verbosity=1).run(suite)
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    if len(sys.argv) == 2 and sys.argv[1] == "--self-test":
        raise SystemExit(self_test())
    try:
        raise SystemExit(run(sys.argv[1:]))
    except SystemExit:
        raise
    except Exception:
        raise SystemExit(2)
