# meteo-mcp-rs

[![CI](https://github.com/gohyperdev/meteo-mcp-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/gohyperdev/meteo-mcp-rs/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-orange.svg)](https://www.rust-lang.org/)

A fast, zero-API-key **Model Context Protocol (MCP)** weather server written in **Rust**, featuring interactive **MCP Apps** — both a classic dashboard (`ui://meteo/dashboard`) and an intent-driven **A2UI 1.0** generative UI (`ui://meteo/a2ui-host`) — powered by the [Open-Meteo](https://open-meteo.com/) API.

**[▶ Live demo](https://gohyperdev.github.io/meteo-mcp-rs/)** — the real dashboard running in your browser against live Open-Meteo data.

Ask Claude (or any MCP Apps–capable host) for the weather and get an interactive dashboard or an adaptive A2UI 1.0 surface tailored to your prompt — outdoor activity readiness, European Air Quality Index (PM2.5/PM10), hourly forecast charts, and multi-city comparisons — rendered directly inside the conversation with zero API keys or external Node/Python runtimes.

| Adaptive Activity Readiness (`intent: "activity"`) | Multi-City Comparison (`intent: "compare"`) |
| :---: | :---: |
| ![A2UI 1.0 Activity Readiness UI](docs/assets/a2ui-activity-readiness.png) | ![A2UI 1.0 Multi-City Comparison UI](docs/assets/a2ui-multi-city-compare.png) |

## Features

- **Single self-contained binary**: `ui/dashboard.html` and `ui-a2ui/dist/index.html` are embedded at compile time (`include_str!`), zero runtime asset dependencies.
- **No API keys required**: Uses Open-Meteo's free Geocoding, Forecast, and Air Quality APIs.
- **MCP Apps (`2026-01-26`) + A2UI 1.0 Generative UI**:
  - Serves `ui://meteo/dashboard` (classic dashboard) and `ui://meteo/a2ui-host` (adaptive A2UI 1.0 generative surface host) with MIME type `text/html;profile=mcp-app`.
  - Attaches `_meta.ui.resourceUri` and `_meta.ui.visibility` metadata to tools.
  - Supports host theme variables (`light` / `dark`), `ResizeObserver` auto-sizing, and inline/fullscreen display modes.
- **Interactive UI-to-Server refreshes & actions**:
  - `get_weather_dashboard` (`visibility: ["model", "app"]`): Geocodes a city name and returns full weather + air quality telemetry.
  - `refresh_by_coords` (`visibility: ["app"]`): App-only hidden tool for instant coordinate-based refreshes and city preset pills without cluttering the LLM's tool list.
  - `get_adaptive_weather` (`visibility: ["model", "app"]`): Composes intent-driven A2UI 1.0 surfaces (`standard`, outdoor `activity` readiness for running/cycling/walking/skiing/winter hiking, snow & ski telemetry, privacy-preserving YouTube ski slope embeds, or concurrent multi-city `compare`) in Polish (default) or English (`language: "en"`).
  - `a2ui_weather_action` (`visibility: ["app"]`): Handles bidirectional A2UI `callAgentFunction` actions (`refreshWeather`, `focusCity`, `setForecastHours`) and returns `updateDataModel` deltas.
- **Graceful degradation**: If air quality telemetry is temporarily unavailable, the weather forecast still succeeds.

## Architecture

```text
┌────────────────────────────────┐       stdio (JSON-RPC)       ┌────────────────────────────────────┐
│    MCP Host (Claude / IDE)     │ ◄──────────────────────────► │            meteo-mcp-rs            │
│                                │                              │                                    │
│  ┌──────────────────────────┐  │  tools/call + structuredData │  • OpenMeteoClient (reqwest)       │
│  │  ui://meteo/a2ui-host    │  │ ◄──────────────────────────► │  • A2UI 1.0 Composer (src/a2ui.rs) │
│  │  (React 19 + A2UI 1.0)   │  │  createSurface /             │  • MeteoServer (rmcp 3.10)         │
│  ├──────────────────────────┤  │  updateDataModel deltas      │  • Embedded ui-a2ui/dist/index.html│
│  │  ui://meteo/dashboard    │  │  resources/read (MCP App)    │  • Embedded ui/dashboard.html      │
│  │  (Classic Dashboard UI)  │  │                              └─────────────────┬──────────────────┘
│  └──────────────────────────┘  │                                                │ HTTPS (rustls)
└────────────────────────────────┘                                                ▼
                                                                       Open-Meteo Public APIs
                                                                (Geocoding / Forecast / Air Quality)
```

## A2UI 1.0 Generative Intents & Weather Catalog

`get_adaptive_weather` dynamically composes an **A2UI 1.0** component tree (`createSurface`) from the reusable weather catalog based on user intent.

> **Note:** the catalog ID `https://meteo-a2ui.dev/catalogs/weather/v1_0/catalog.json` is an **identifier**, not a fetchable URL. A2UI uses URI-shaped catalog IDs to match components between the server and the renderer; the catalog itself ships embedded in the `ui://meteo/a2ui-host` bundle, so nothing is downloaded at runtime.

| Intent | Example Prompt | Composed A2UI Surface |
| --- | --- | --- |
| `activity` (`skiing` / `winter_hiking`) | *"Jakie są warunki na narty w Zakopanem?"* / *"Ski conditions in Zermatt"* | `ActivityRecommendationBanner` + `SnowConditionsCard` (snow base, 24h/7d snowfall, 0°C freezing level, lift wind gusts) + `SkiResortVideoCard` (`youtube-nocookie.com` façade) + `HourlyForecastChart` |
| `activity` (`running` / `cycling` / `walking`) | *"Can I go for a run in Warsaw right now?"* | `ActivityRecommendationBanner` (with winter black-ice detection) + `AirQualityGauge` + focused `3h` `HourlyForecastChart` |
| `compare` (`now` / `today` / `weekend`, 2–6 cities) | *"Compare ski conditions in Białka Tatrzańska, Szczyrk, and Zieleniec"* | `MultiCityComparisonTable` (auto-adds snow column when snow is present) + per-city `CurrentWeatherCard`s + focused `SnowConditionsCard`, `SkiResortVideoCard`, and `HourlyForecastChart` |
| `standard` | *"Show adaptive weather for Tokyo"* | `CurrentWeatherCard` + `SnowConditionsCard` (auto-injected when snow is present) + `AirQualityGauge` + `24h` `HourlyForecastChart` |

### Language

Pass `language` to choose the UI language: `"pl"` (default, unchanged behaviour) or `"en"`. It applies consistently to geocoded place and country names, all server-composed text (activity verdicts, summaries, air-quality ratings and advice, chart and table titles), and the catalog component labels in the A2UI host. The value is stored in the surface data model at `/prefs/language` and sent back with every interactive action, so refreshes, city focus, and forecast-horizon changes stay in the same language. Locale aliases such as `en-US` / `pl-PL` are accepted.

```json
{
  "name": "get_adaptive_weather",
  "arguments": {
    "city": "London",
    "intent": "activity",
    "activity": "running",
    "language": "en"
  }
}
```

This renders e.g. *"Running · London"* with the headline *"Running: good conditions to head out"*, an English air-quality rating (*Good / Fair / Moderate / Poor*), and English labels (*Refresh data*, *Feels like*, *Hourly forecast*). Omit `language` (or pass `"pl"`) for the Polish UI (*"Bieganie · Londyn"*).

Interactive UI controls (clicking a city row, switching `3h / 12h / 24h` forecast horizon, refreshing telemetry, or toggling `°C / °F`) invoke `callAgentFunction` → handled directly by the app-only `a2ui_weather_action` tool via lightweight `updateDataModel` JSON Pointer deltas without extra LLM round-trips.

## Quick Start

### Homebrew (macOS / Linux)

```bash
brew install gohyperdev/tap/meteo-mcp-rs
```

### Download prebuilt binaries

Grab the latest archive for your platform from [GitHub Releases](https://github.com/gohyperdev/meteo-mcp-rs/releases/latest) (each release also includes `SHA256SUMS.txt`):

| Platform | Architecture | Archive |
| --- | --- | --- |
| macOS | Apple Silicon (`arm64`) | `meteo-mcp-rs-<version>-aarch64-apple-darwin.tar.gz` |
| macOS | Intel (`x86_64`) | `meteo-mcp-rs-<version>-x86_64-apple-darwin.tar.gz` |
| Linux | `x86_64` | `meteo-mcp-rs-<version>-x86_64-unknown-linux-gnu.tar.gz` |
| Linux | `arm64` (`aarch64`) | `meteo-mcp-rs-<version>-aarch64-unknown-linux-gnu.tar.gz` |
| Windows | `x86_64` | `meteo-mcp-rs-<version>-x86_64-pc-windows-msvc.zip` |

Example install of the latest release on macOS / Linux (set `TARGET` to your platform from the table above):

```bash
TARGET=aarch64-apple-darwin
# Resolve the latest release tag (e.g. v0.2.0), since archive names include the version
VERSION=$(curl -fsSLI -o /dev/null -w '%{url_effective}' https://github.com/gohyperdev/meteo-mcp-rs/releases/latest | sed 's#.*/tag/##')
curl -fsSL "https://github.com/gohyperdev/meteo-mcp-rs/releases/download/${VERSION}/meteo-mcp-rs-${VERSION}-${TARGET}.tar.gz" | tar -xz
sudo mv "meteo-mcp-rs-${VERSION}-${TARGET}/meteo-mcp-rs" /usr/local/bin/
```

On macOS, if Gatekeeper blocks an unsigned downloaded binary:

```bash
xattr -d com.apple.quarantine /usr/local/bin/meteo-mcp-rs
```

### Build from source

Requires Rust toolchain (`rustc` 1.88+ / edition 2024).

```bash
git clone https://github.com/gohyperdev/meteo-mcp-rs.git
cd meteo-mcp-rs
cargo build --release
```

The binary is compiled to `target/release/meteo-mcp-rs`.

### Install via Cargo

From [crates.io](https://crates.io/crates/meteo-mcp-rs) (compiles from source, requires the Rust toolchain; `--locked` builds with the exact dependency versions the release was tested against):

```bash
cargo install --locked meteo-mcp-rs
```

With [cargo-binstall](https://github.com/cargo-bins/cargo-binstall) (downloads the prebuilt binary from GitHub Releases, no compilation):

```bash
cargo binstall meteo-mcp-rs
```

Or straight from the repository:

```bash
cargo install --git https://github.com/gohyperdev/meteo-mcp-rs
```

### Configure in Claude Desktop

Add to your `claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "meteo": {
      "command": "/absolute/path/to/meteo-mcp-rs"
    }
  }
}
```

### Configure in Claude Code

```bash
claude mcp add meteo /absolute/path/to/meteo-mcp-rs
```

### Test with MCP Inspector

```bash
npx @modelcontextprotocol/inspector ./target/release/meteo-mcp-rs
```

## Tools & Resources

### Tools

| Tool | Visibility | Arguments | Description |
| --- | --- | --- | --- |
| `get_weather_dashboard` | `["model", "app"]` | `city: string`, `language?: "pl" \| "en"` | Geocodes a city and returns current weather, 24h hourly, 7-day forecast, and EU AQI telemetry. `language` controls geocoded place names (default `pl`). |
| `refresh_by_coords` | `["app"]` | `name: string`, `latitude: number`, `longitude: number` | App-only tool used by the interactive UI to refresh or switch preset cities without geocoding. |
| `get_adaptive_weather` | `["model", "app"]` | `city?: string`, `cities?: string[]`, `intent?: "standard" \| "activity" \| "compare"`, `activity?: "running" \| "cycling" \| "walking" \| "skiing" \| "winter_hiking"`, `hours?: number`, `timeframe?: "now" \| "today" \| "weekend"`, `language?: "pl" \| "en"`, `youtube_url?: string` | Composes an intent-driven A2UI 1.0 generative weather surface (ski/snow & outdoor activity readiness, YouTube slope video embeds, multi-city comparison for up to 6 cities, or tailored forecast). `language` (default `pl`) localizes place names, server-composed text, and UI labels. |
| `a2ui_weather_action` | `["app"]` | `surfaceId: string`, `functionCallId: string`, `call: string`, `args?: object` | App-only bidirectional A2UI action handler returning `updateDataModel` and `agentFunctionResponse` deltas. `args.language` (bound to `/prefs/language`) keeps refreshes in the surface's language. |

### Resources

| URI | MIME Type | Description |
| --- | --- | --- |
| `ui://meteo/dashboard` | `text/html;profile=mcp-app` | Self-contained HTML/CSS/SVG/JS interactive weather dashboard (`include_str!`). |
| `ui://meteo/a2ui-host` | `text/html;profile=mcp-app` | Self-contained single-file React + A2UI 1.0 generative weather renderer (`include_str!`). |

## Development

```bash
# Rebuild the embedded single-file A2UI 1.0 host (only needed when editing ui-a2ui/)
(cd ui-a2ui && npm ci && npm run build)

# Or run the A2UI host in standalone browser preview mode with demo scenarios
(cd ui-a2ui && npm run dev)

# Check Rust formatting
cargo fmt --all -- --check

# Lint
cargo clippy --all-targets -- -D warnings

# Run unit & mock-HTTP integration tests
cargo test

# Run with debug logs (written to stderr; stdout stays reserved for MCP JSON-RPC)
RUST_LOG=meteo_mcp_rs=debug cargo run
```

## Links

- [GitHub Releases](https://github.com/gohyperdev/meteo-mcp-rs/releases) — prebuilt binaries + `SHA256SUMS.txt`
- [crates.io](https://crates.io/crates/meteo-mcp-rs)
- MCP Registry name: `mcp-name: io.github.gohyperdev/meteo-mcp-rs`
- [Homebrew tap](https://github.com/gohyperdev/homebrew-tap)
- [Live demo (GitHub Pages)](https://gohyperdev.github.io/meteo-mcp-rs/)

## License

MIT — see [LICENSE](LICENSE).
