# LinkedIn weekly sync

Local aggregate only. LearnForge does not scrape LinkedIn, store a session, or open a network connection for this file.

Orca collects the numbers you can already see and runs:

```bash
python3 apps/desktop/src-tauri/src/linkedin_sync.py \
  --date YYYY-MM-DD \
  --impressions N --views N --searches N \
  --connections N
```

`--date` is the Australia/Brisbane observation day. The row is stored under that week's Monday in `~/Library/Application Support/learnforge/linkedin-weekly.json` (mode `600`, same folder as `career-tools.json`).

- `--impressions`, `--views`, `--searches`: 7-day totals only.
- `--connections`: snapshot, not a 7-day total.
- Omit a flag for null. Pass `0` for a real zero.
- Same Monday updates one row. A later observation can fill or correct fields you pass. An earlier observation is refused (exit 3) and does not touch the file.
- Exit 2 is bad input or a sidecar that cannot be read.

The menu-bar career tools read this file on load. A manual week replaces the sync row for that Monday. Missing metrics render as `—`. Deltas appear only for weeks seven days apart, and only for metrics present on both rows. Reload sync reads the file again.

Check the writer without your real directory:

```bash
python3 apps/desktop/src-tauri/src/linkedin_sync.py --self-test
```
