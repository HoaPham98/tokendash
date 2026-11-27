# Examples & Local API Integrations

The AI Usage daemon runs a local HTTP server on **`http://127.0.0.1:3848`** (and binds `0.0.0.0:3848` for LAN access) with CORS enabled. Any external desktop widget, wallpaper, status bar, or script can consume live telemetry without spawning `ccusage` directly.

## Included Examples

| Example | Platform | Description | Guide |
|---|---|---|---|
| **Rainmeter Skin** | Windows | Minimal desktop `Card.ini` & `Bar.ini` HUDs polling `/api/usage` | [examples/rainmeter/README.md](./rainmeter/README.md) |
| **Lively Wallpaper** | Windows | Interactive *25th Hour* web wallpaper with live AI Usage HUD | [examples/lively-wallpaper/README.md](./lively-wallpaper/README.md) |

## Exposed HTTP Endpoints

| Method | Endpoint | Description |
|---|---|---|
| `GET` | `/api/usage` | Compact summary (`today_cost`, `today_tokens`, `total_cost`, `cache_hit_pct`, `models[]`, `timeline[]`, `grass[]`). Cached 15s TTL. |
| `GET` | `/api/sessions` | Compact session list (`total_sessions`, `total_cost`, `total_tokens`, `sessions[]`). Cached 15s TTL. |
| `GET` | `/api/analytics` | Full analytics dataset (`daily[]`, `monthly[]`, `sessions[]`, `model_breakdowns[]`, `agents[]`, `models[]`, `providers[]`). Supports `?refresh=true`. |
| `GET` | `/api/refresh` | Forces a fresh `ccusage` scan and returns the updated `/api/usage` payload. |
| `GET` | `/api/info` | Returns `{ local_ip, port, url }` for LAN discovery. |
| `GET` | `/api/engine/status` | Returns installed and latest `ccusage` CLI versions and `install_path`. |
| `POST` | `/api/engine/update` | Downloads and atomically updates the platform `ccusage` binary. |

## Building Your Own Integration

Example `curl` / `jq` snippet for macOS/Linux status bars (e.g., SketchyBar, Waybar, Polybar):

```bash
curl -s http://127.0.0.1:3848/api/usage | jq -r '"$\(.today_cost | tostring) · \(.cache_hit_pct | floor)% cache"'
```
