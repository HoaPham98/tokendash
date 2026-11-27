# Lively Wallpaper Example (The 25th Hour + AI Usage HUD)

An interactive HTML/CSS/JS live wallpaper for [Lively Wallpaper](https://www.rocksdanister.com/lively/) combining an ambient *25th Hour* clock/visualizer with a live AI Usage HUD powered by `http://127.0.0.1:3848/api/usage`.

## Prerequisites

1. **AI Usage** daemon running on port `3848`.
2. [Lively Wallpaper](https://www.rocksdanister.com/lively/) installed on Windows.

## Packaging & Installation

From the repository root, run:

```powershell
pnpm run pack:wallpaper
```

This creates `dist/lively-25th-hour-aiusage.zip`.

1. Open **Lively Wallpaper**.
2. Click **Add Wallpaper** (`+`).
3. Drag and drop `dist/lively-25th-hour-aiusage.zip` into Lively.
4. Right-click the wallpaper and choose **Customize** to configure HUD options defined in `LivelyProperties.json`.
