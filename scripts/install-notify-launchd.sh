#!/usr/bin/env bash
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN_PATH="$REPO_DIR/target/release/learnforge"
PLIST_PATH="$HOME/Library/LaunchAgents/com.shengwei.learnforge.notify.plist"
LOG_DIR="$REPO_DIR/data/logs"

mkdir -p "$LOG_DIR" "$(dirname "$PLIST_PATH")"

if [[ ! -x "$BIN_PATH" ]]; then
  echo "Building release binary first..."
  (cd "$REPO_DIR" && cargo build --release -p learnforge-cli)
fi

cat > "$PLIST_PATH" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.shengwei.learnforge.notify</string>
    <key>ProgramArguments</key>
    <array>
        <string>$BIN_PATH</string>
        <string>--config</string>
        <string>$REPO_DIR/config/learnforge.toml</string>
        <string>--portfolio</string>
        <string>$REPO_DIR/config/portfolio.toml</string>
        <string>notify</string>
    </array>
    <key>WorkingDirectory</key>
    <string>$REPO_DIR</string>
    <key>StartCalendarInterval</key>
    <array>
        <dict>
            <key>Hour</key>
            <integer>8</integer>
            <key>Minute</key>
            <integer>30</integer>
        </dict>
        <dict>
            <key>Hour</key>
            <integer>19</integer>
            <key>Minute</key>
            <integer>30</integer>
        </dict>
    </array>
    <key>StandardOutPath</key>
    <string>$LOG_DIR/notify.stdout.log</string>
    <key>StandardErrorPath</key>
    <string>$LOG_DIR/notify.stderr.log</string>
</dict>
</plist>
EOF

launchctl unload "$PLIST_PATH" 2>/dev/null || true
launchctl load "$PLIST_PATH"
echo "Installed daily iPhone ntfy LaunchAgent: $PLIST_PATH (08:30 & 19:30 AEST)"
