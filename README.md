<div align="center">
  <img src="assets/app-icon/windows.png" alt="Aquanter Surface icon" width="88" height="88" />

  <h1>Aquanter Surface</h1>

  <p>
    <strong>Native GPU-accelerated order-flow charting, AI market analysis, and trading terminal for crypto markets.</strong>
  </p>

  <p>
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPLv3-blue.svg" alt="License: GPL v3" /></a>
    <a href="https://github.com/iced-rs/iced"><img src="https://iced.rs/badge.svg" alt="Made with iced" /></a>
    <img src="https://img.shields.io/badge/Exchanges-Binance%20%7C%20Bybit%20%7C%20Hyperliquid%20%7C%20OKX%20%7C%20MEXC-10b981" alt="Supported Exchanges" />
    <img src="https://img.shields.io/badge/MCP-Streamable%20HTTP-6366f1" alt="MCP Server Ready" />
  </p>

  <p>
    <strong>English</strong> &nbsp;·&nbsp; <a href="README.zh-CN.md">简体中文</a>
  </p>

  <p>
    <a href="#whats-new-in-aquanter-surface">What's New</a> &nbsp;·&nbsp;
    <a href="#ai-analysis--mcp-server">AI &amp; MCP</a> &nbsp;·&nbsp;
    <a href="#trading-panel--event-contracts">Trading</a> &nbsp;·&nbsp;
    <a href="#core-platform">Core Platform</a> &nbsp;·&nbsp;
    <a href="#market-data">Market Data</a> &nbsp;·&nbsp;
    <a href="#installation">Installation</a> &nbsp;·&nbsp;
    <a href="#license">License</a>
  </p>
</div>

<br />

<div align="center">
  <img
    src="assets/screenshot-en.png"
    alt="Aquanter Surface — 3K Retina order-flow workspace showing BTCUSDT perpetual candlesticks with Session VWAP and CVD Pro, 100ms GPU shader heatmap, DOM ladder, Time & Sales, simulated trading panel, and AI market analysis"
    width="100%"
  />
  <br />
  <sub>
    <em>Multi-pane workspace: BTCUSDT PERP 15m/5m Order Flow, Session VWAP &amp; CVD Pro · 100ms GPU Shader Heatmap · DOM Ladder &amp; Time &amp; Sales · Integrated Trading Panel · AI Market Analysis</em>
  </sub>
</div>

<br />

Aquanter Surface is a native Rust desktop platform for real-time crypto order-flow analysis, built on top of [Flowsurface](https://github.com/flowsurface-rs/flowsurface) and powered by [iced](https://github.com/iced-rs/iced) + `wgpu`. It connects directly to **Binance**, **Bybit**, **Hyperliquid**, **OKX**, and **MEXC** with zero telemetry.

> [!NOTE]
> **Unofficial Fork.** Aquanter Surface is an independent fork of [flowsurface-rs/flowsurface](https://github.com/flowsurface-rs/flowsurface), maintained by Aquanter. It is not affiliated with or endorsed by the Flowsurface project. Please report issues in this repository, not upstream.

> [!CAUTION]
> **Disclaimer.** Provided for research and educational purposes only. Nothing in this software constitutes financial or investment advice. Aquanter does not provide brokerage, custody, order matching, or trading services. Live trading features act exclusively on your own exchange account using your own API keys, at your own risk.

---

## What's New in Aquanter Surface

Everything below is added on top of upstream Flowsurface. All upstream capabilities remain available.

| Area | Highlights |
| --- | --- |
| **AI Market Analysis** | Live multi-timeframe order-flow snapshots, 9 LLM providers (incl. local OpenAI-compatible endpoints), directional scoring, outcome history, and direct chart overlays |
| **Local MCP Server** | Built-in Streamable HTTP MCP endpoint for external AI agents (e.g. Claude Code) to inspect live charts, manage alerts, and queue orders with mandatory in-app confirmation |
| **Trading Panel** | Integrated Futures order entry with chart lines & drag-to-edit orders, Binance Testnet, Local Cross-Margin Simulation, Binance Live (Beta), and Event Contract simulator |
| **Smart Alerts** | Price-touch, volume-change, and bar-close rules triggering in-app toasts, OS notifications, or automatic AI analysis |
| **Order-Flow Suite** | Cross-venue order-flow aggregation with basis correction, enhanced Footprint, pulled/absorbed liquidity walls on Heatmap, delta volume profiles, and 8 extra Pro indicators |
| **Localization & UX** | Built-in **English** and **Simplified Chinese (`简体中文`)** UI, full IANA time zones, and isolated data/keychain migration |

### AI Analysis & MCP Server

- **Live Market Snapshots**: Captures price action, buy/sell delta, order-book depth, open interest, liquidations, and multi-timeframe context directly from the active Kline/Footprint pane.
- **9 LLM Providers**: Supports **OpenAI**, **OpenRouter**, **DeepSeek**, **xAI (Grok)**, **Groq**, **Mistral**, **Anthropic**, **Gemini**, or any **Custom OpenAI-compatible** endpoint (such as local Ollama). API keys are stored securely in the OS keychain.
- **Structured Trade Plans & Chart Overlays**: Scores directional setups with bullish/bearish ratings, confidence, and signal validity, draws support/resistance levels and entry/SL/TP plans directly on the analyzed chart, and logs history with outcome tracking and confidence filters.
- **Alert-Driven Automation**: Optionally runs an AI analysis automatically whenever a market alert fires.
- **Local MCP Server**: Exposes a local Streamable HTTP MCP server (`http://127.0.0.1:47821/mcp`) secured by a locally generated Bearer token (`mcp-token.txt`) and strict `Origin` checks. External AI agents can inspect live order flow, switch symbols/timeframes, manage alerts, and queue orders (**orders are never sent until you confirm them inside the app**).

<details>
<summary><strong>Available MCP Tools &amp; Quick Setup</strong></summary>

Enable the MCP server inside the **AI Analysis** panel settings and copy the one-line setup command (e.g. for Claude Code):

```bash
claude mcp add --transport http aquanter-surface http://127.0.0.1:47821/mcp \
  --header "Authorization: Bearer <your-local-mcp-token>"
```

| Category | Tools |
| --- | --- |
| **Charts & Navigation** | `list_charts`, `get_chart_snapshot`, `switch_symbol`, `set_timeframe` |
| **Alerts & History** | `list_alerts`, `add_alert`, `remove_alert`, `get_alert_history`, `get_ai_history` |
| **Trading *(opt-in)*** | `get_account`, `place_order` *(queued for confirmation)*, `close_position` *(queued for confirmation)* |

</details>

### Trading Panel & Event Contracts

- **Chart-Integrated Execution**: Manage leverage, Cross/Isolated margin, risk/reward sizing, stop-loss, and take-profit levels with active positions, fills, and drag-to-edit orders rendered directly on the chart.
- **Three Trading Modes**:
  - **Binance Testnet** *(default)* — test live API workflows risk-free.
  - **Local Simulation** — paper trading with true cross-margin liquidation modeling and configurable maker/taker fees.
  - **Binance Live *(Beta)*** — direct execution on your own account with optional per-order confirmation.
- **Event Contract Simulator**: Simulated binary Up/Down contracts opened and settled locally, complete with a dedicated event contract chart, W/L chart badges, and unified history filters.

### Alerts

- Create rules for **price touches**, **volume changes**, and **bar closes** attached to any chart pane.
- Configure per-rule actions: in-app toast notification, native OS notification, and/or automatic AI market analysis.

### Order-Flow Tools & Pro Indicators

- **Cross-Venue Aggregation**: Merge order flow for the same coin across multiple exchanges into a single chart directly from the ticker selector, with optional spot/perp basis correction.
- **Footprint Enhancements**: Automatic tick sizing, extended tick multipliers, per-row delta display when bid/ask text won't fit, transparent order-book overlay, and a docked summary.
- **GPU Shader Heatmap**: Real-time markers and counters for **pulled** and **absorbed** liquidity walls, plus a **Delta** display mode for the volume profile.
- **Kline Upgrades**: Cross-pane crosshair synchronization, latest-price right-edge padding, Session & Anchored VWAP with deviation bands, and drawn volume profiles with configurable row resolution.
- **Extra Bundled Pro Indicators**:
  `pro-cvd` · `pro-open-interest` · `oi-delta-divergence` · `oi-flow-net` · `oi-weighted-delta` · `order-flow-bias` · `liquidation-pressure` · `stoch-rsi`

### Localization, Time Zones & Reliability

- **Bilingual UI**: Switch seamlessly between **English** and **简体中文** in **Settings**.
- **Full IANA Time Zones**: Choose any IANA time zone (not limited to UTC and Local).
- **Data Reliability**: Includes fixes for unpublished Binance daily archives, starved perp depth streams, and an hourly trade cache.

<details>
<summary><strong>Upstream Compatibility &amp; First-Launch Migration</strong></summary>

- **Isolated Data Directory**: Aquanter Surface stores all state in its own `aquanter-surface/` data folder.
- **One-Time Import**: On first launch, settings, layouts, custom indicators, and AI/alert/trading history are copied once from an existing upstream `flowsurface/` directory (excluding the market data cache). Saved API keys and proxy/server credentials are copied similarly from `flowsurface.*` to `aquanter-surface.*` keychain entries. Your upstream installation remains completely untouched.
- **Catalog Compatibility**: Upstream community indicators from `https://api.flowsurface.com` remain fully compatible.

</details>

---

## Core Platform

Built on Flowsurface's high-performance order-flow engine:

- **Four Specialized Pane Types**
  - **Candlestick / Footprint**: Footprints, volume & TPO profiles, Big Trades, scriptable indicators, and custom tick-based intervals. See [Indicators](#indicators) and [Studies](#studies).
  - **Heatmap (Historical DOM)**: GPU-accelerated time-series order-book heatmap combining live trades and resting liquidity with customizable price grouping and intervals.
  - **DOM / Ladder**: Live grouped order book alongside recent executed trade volume and chase tracker.
  - **Time & Sales**: Real-time trade tape with buy/sell pressure ratio bar, mergeable across multiple tickers.
- **Workspace & Ergonomics**: Persistent multi-layouts, chart presets, editable themes & color palettes (including `aquanter_dark`), real-time trade-driven audio effects, and multi-window/monitor support on macOS and Linux.[\*](#platform-notes)

---

## Market Data

- **Live Streams**: Trades, order-book depth, and klines stream directly from exchange WebSockets (**Binance**, **Bybit**, **Hyperliquid**, **OKX**, **MEXC**).
- **Historical Klines, Open Interest & Ticker Stats**: Always fetched via exchange REST APIs regardless of trade-backfill mode.
- **Historical Trades Backfill**: Optional visible-range backfill on time-based candlestick charts, configurable in **Settings → Network**:

| Mode | Scope | How It Works |
| --- | --- | --- |
| **Off** | All exchanges | Live WebSocket stream only; no historical trade backfill. |
| **Exchange** | Binance *(spot, linear, inverse)* | Fetches directly from Binance's public REST API and bulk mirrors ([data.binance.vision](https://data.binance.vision/)). Daily archives are cached locally on disk; intraday ranges are paginated and rate-limited. |
| **Server** | All supported exchanges | Fetches from any server exposing `GET /trades.arrow` (reference implementation: [`flowsurface-server`](https://github.com/flowsurface-rs/server) backed by DuckDB; see [protocol docs](https://github.com/flowsurface-rs/server#get-tradesarrow)). |

---

## Indicators

Candlestick charts ship with [bundled core & pro indicators](data/indicators/README.md) and support custom scriptable indicators.

- **Catalog Browser**: Open a chart pane's **Indicators** sidebar and click **+** to browse the community manifest from `https://api.flowsurface.com` (built from the [catalog repository](https://github.com/flowsurface-rs/indicators/tree/main/sources)). Sources are checksum-verified and compiled locally on install.
- **Manual Install**: Open **Settings → Open data folder**, place `.ind` files inside `indicators/`, and restart the app.
  - Data directory override: `$AQUANTER_SURFACE_DATA_PATH` *(default: platform data dir under `aquanter-surface/`)*
  - Indicators directory override: `$AQUANTER_SURFACE_INDICATORS_PATH`
- **Authoring Custom Indicators**: Read the [Indicator Language Reference](indicator-engine/LANGUAGE.md) and [CLI Workflow](indicator-engine/README.md#cli).

## Studies

Footprint charts require **Trade data** enabled in pane settings and sufficient zoom for bid/ask columns to render. Historical trade backfill is optional (**Settings → Network**).

<details>
<summary><strong>Profile Source &amp; Study Implementation Notes</strong></summary>

- **Single Profile Source per Pane**: A pane uses either **_candle-based_** or **_trade-based_** profiles. Same-source studies can coexist (one visible-range profile, one recurring profile, one TPO); `Big Trades` is trade-only and independent.
- **Candle-Based Studies**: Approximated from lower-timeframe klines (`1m` up to `2h`, `3m` up to `4h`, `5m` up to `12h`, `15m` above). Volume is distributed across each candle's high–low range and treated as buy when `close >= open`, else sell.
- **Trade-Based Studies**: Computed from actual trade prints for higher precision; requires trade data (and optional backfill) with higher compute cost.
- **TPO Anchors**: Anchored in UTC; Initial Balance (IB) covers the first hour from the profile start (including weekly/monthly profiles).
- **Big Trades**: Filters by quote-currency notional; rings visually group concurrent prints.

</details>

---

## Installation

Prebuilt binaries are not published yet. Build directly from source:

### Requirements

- [Rust toolchain](https://www.rust-lang.org/tools/install) (Edition 2024)
- [Git](https://git-scm.com/)
- System libraries:
  - **Windows**: No additional dependencies required
  - **macOS**: Xcode Command Line Tools (`xcode-select --install`)
  - **Linux**:
    - Debian / Ubuntu: `sudo apt install build-essential pkg-config libasound2-dev`
    - Arch Linux: `sudo pacman -S base-devel alsa-lib`
    - Fedora: `sudo dnf install gcc make alsa-lib-devel`

### Build & Run

```bash
git clone https://github.com/aquanter-labs/aquanter-surface.git
cd aquanter-surface

cargo build --release
cargo run --release
```

### Platform Notes

<details open>
<summary><strong>Windows</strong></summary>

> [!WARNING]
> Multi-window popout support is currently disabled on Windows due to a [redraw issue](https://github.com/rust-windowing/winit/issues/3648) affecting `iced`'s `winit` backend.

</details>

---

## Privacy

Aquanter Surface contains **no telemetry, analytics, or user accounts**. AI, trading, MCP, and proxy features only communicate with endpoints you explicitly configure. See [PRIVACY.md](PRIVACY.md) for the complete list of network contacts and local storage behavior.

## Acknowledgments

- **Upstream**: [Flowsurface](https://github.com/flowsurface-rs/flowsurface) by akenshaw and contributors, upon which this project is built
- **Code Signing (Upstream)**: [SignPath.io](https://about.signpath.io/) with certificates from the [SignPath Foundation](https://signpath.org/)
- **Inspiration**: [Kraken Desktop](https://www.kraken.com/desktop) (formerly Cryptowatch) and [Halloy](https://github.com/squidowl/halloy) for foundational architecture
- **GUI Framework**: [iced](https://github.com/iced-rs/iced)

## License

Aquanter Surface is a modified version of Flowsurface and is released under [GPL-3.0-or-later](LICENSE). Individual workspace components retain their respective licenses:

| Component | License |
| --- | --- |
| Application, data crate, and [bundled indicators](data/indicators/README.md) | [GPL-3.0-or-later](LICENSE) |
| Indicator engine and CLI (`aquanter-indicator`) | [Apache-2.0](indicator-engine/LICENSE) |
| [Indicator catalog](https://github.com/flowsurface-rs/indicators) and documentation | [Apache-2.0](https://github.com/flowsurface-rs/indicators/blob/main/LICENSE) |
| Exchange adapters (`aquanter-surface-exchange`) | [MIT](exchange/LICENSE) |

Contributions follow the license of the modified component. Submit community catalog indicators to the [indicators repository](https://github.com/flowsurface-rs/indicators/blob/main/CONTRIBUTING.md).
