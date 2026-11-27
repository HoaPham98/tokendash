# Rainmeter Skin Example (`AIUsage`)

A lightweight Rainmeter desktop HUD for Windows that polls `http://127.0.0.1:3848/api/usage` and displays today's AI spend, token count, cache hit rate, and top models.

## Variants

- **`AIUsage\Card\Card.ini`**: Compact multi-line desktop card.
- **`AIUsage\Bar\Bar.ini`**: Slim horizontal status bar.

## Prerequisites

1. **AI Usage** daemon running on port `3848`.
2. [Rainmeter](https://www.rainmeter.net/) installed on Windows.

## Installation

From the repository root, run:

```powershell
pnpm run install:skin
```

Or run the script directly with an activation option (`Card`, `Bar`, `Both`, or `None`):

```powershell
powershell -ExecutionPolicy Bypass -File examples/rainmeter/install-rainmeter-skin.ps1 -Activate Card
```

The installer detects your Rainmeter `Skins` folder from `%APPDATA%\Rainmeter\Rainmeter.ini` (or `Documents\Rainmeter\Skins`), copies `examples/rainmeter/AIUsage`, and refreshes Rainmeter automatically.
