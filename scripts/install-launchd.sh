#!/usr/bin/env bash
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN_PATH="$REPO_DIR/target/release/learnforge"
PLIST_PATH="$HOME/Library/LaunchAgents/com.shengwei.learnforge.digest.plist"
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
    <string>com.shengwei.learnforge.digest</string>
    <key>ProgramArguments</key>
    <array>
        <string>$BIN_PATH</string>
        <string>--config</string>
        <string>$REPO_DIR/config/learnforge.toml</string>
        <string>--sources</string>
        <string>$REPO_DIR/config/sources.toml</string>
        <string>digest</string>
    </array>
    <key>WorkingDirectory</key>
    <string>$REPO_DIR</string>
    <key>EnvironmentVariables</key>
    <dict>
        <key>PATH</key>
        <string>/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin</string>
    </dict>
    <key>StartCalendarInterval</key>
    <dict>
        <key>Hour</key>
        <integer>7</integer>
        <key>Minute</key>
        <integer>30</integer>
    </dict>
    <key>StandardOutPath</key>
    <string>$LOG_DIR/digest.stdout.log</string>
    <key>StandardErrorPath</key>
    <string>$LOG_DIR/digest.stderr.log</string>
</dict>
</plist>
EOF

launchctl unload "$PLIST_PATH" 2>/dev/null || true
launchctl load "$PLIST_PATH"
echo "Installed and loaded LaunchAgent: $PLIST_PATH (runs daily at 07:30)"
