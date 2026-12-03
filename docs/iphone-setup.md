# iPhone Home Screen Widget + Push Notifications Setup (2 Minutes, $0)

## 1. iPhone Native Home Screen Widget (Scriptable)
1. Install the free **Scriptable** app from the iOS App Store.
2. Open Scriptable → tap **`+`** → paste the contents of `docs/iphone-widget-scriptable.js` → name it `LearnForge Job Hunt`.
3. Long-press your iPhone Home Screen → tap **`+`** → pick **Scriptable (Medium)** → tap the widget → select **`LearnForge Job Hunt`**.
4. It reads `https://learnforge-alpha.vercel.app/snapshot.json` automatically and opens the full LearnForge PWA on tap!

## 2. iPhone Push Notifications (ntfy — Free, Instant)
1. Install the free **ntfy** app from the iOS App Store.
2. Tap **`+`** in ntfy and subscribe to a **private hard-to-guess topic name**, e.g. `henry-learnforge-9482x`.
3. On your Mac, save that secret topic into macOS Keychain:
   ```bash
   security add-generic-password -a "$USER" -s learnforge-ntfy-topic -w "henry-learnforge-9482x" -U
   ```
4. Send a test push right now:
   ```bash
   /Users/tsaishengwei/workspace/github.com/Sheng-wei-Tsai/projects/learnforge/target/release/learnforge notify
   ```
5. Install the automatic daily 08:30 & 19:30 AEST push schedule:
   ```bash
   bash /Users/tsaishengwei/workspace/github.com/Sheng-wei-Tsai/projects/learnforge/scripts/install-notify-launchd.sh
   ```

## 3. Daily Job-Hunt Sync Loop (15 Seconds)
Whenever you apply to a Brisbane / AU-Remote job:
```bash
# Log the application
python3 ~/workspace/jobs/ai-era-job-kit/scripts/funnel.py add \
  --file ~/job-search/funnel.csv \
  --company "Octopus Deploy" --role "Software Engineer" --source cold --resume-version au-v2

# Refresh your iPhone Widget & Vercel PWA
cd ~/workspace/github.com/Sheng-wei-Tsai/projects/learnforge
./target/release/learnforge export-web
git add apps/desktop/public/snapshot.json && git commit -m "chore: sync job hunt snapshot" && git push
```
