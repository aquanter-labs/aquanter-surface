<div align="center">
  <img src="assets/app-icon/windows.png" alt="Aquanter Surface 图标" width="88" height="88" />

  <h1>Aquanter Surface</h1>

  <p>
    <strong>面向加密货币市场的原生 GPU 加速订单流图表、AI 市场分析与一体化交易终端。</strong>
  </p>

  <p>
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPLv3-blue.svg" alt="许可证: GPL v3" /></a>
    <a href="https://github.com/iced-rs/iced"><img src="https://iced.rs/badge.svg" alt="基于 iced 构建" /></a>
    <img src="https://img.shields.io/badge/交易所-Binance%20%7C%20Bybit%20%7C%20Hyperliquid%20%7C%20OKX%20%7C%20MEXC-10b981" alt="支持交易所" />
    <img src="https://img.shields.io/badge/MCP-Streamable%20HTTP-6366f1" alt="内置 MCP 服务" />
  </p>

  <p>
    <a href="README.md">English</a> &nbsp;·&nbsp; <strong>简体中文</strong>
  </p>

  <p>
    <a href="#aquanter-surface-专属增强">专属增强</a> &nbsp;·&nbsp;
    <a href="#ai-市场分析与本地-mcp-服务">AI 与 MCP</a> &nbsp;·&nbsp;
    <a href="#交易面板与事件合约">交易面板</a> &nbsp;·&nbsp;
    <a href="#核心平台能力">核心能力</a> &nbsp;·&nbsp;
    <a href="#行情与历史数据">行情数据</a> &nbsp;·&nbsp;
    <a href="#安装与源码构建">安装构建</a> &nbsp;·&nbsp;
    <a href="#开源协议">开源协议</a>
  </p>
</div>

<br />

<div align="center">
  <img
    src="assets/screenshot-zh.png"
    alt="Aquanter Surface 中文界面 3K 高清截图：展示 BTCUSDT 永续合约 15m/5m 订单流与 Session VWAP、CVD Pro、100ms GPU 流动性热力图、DOM 深度阶梯、逐笔成交、模拟交易面板及 AI 市场分析"
    width="100%"
  />
  <br />
  <sub>
    <em>多窗格工作区：BTCUSDT 永续 15m/5m 订单流、Session VWAP 与 CVD Pro · 100ms GPU 着色器热力图 · DOM 深度与逐笔成交 · 交易面板 · AI 市场分析</em>
  </sub>
</div>

<br />

Aquanter Surface 是一款基于 [Flowsurface](https://github.com/flowsurface-rs/flowsurface) 深度定制的原生 Rust 桌面端加密货币订单流分析平台，采用 [iced](https://github.com/iced-rs/iced) + `wgpu` 硬件渲染。直连 **Binance**、**Bybit**、**Hyperliquid**、**OKX** 和 **MEXC** 行情接口，无任何遥测或统计追踪。

> [!NOTE]
> **非官方分支声明。** Aquanter Surface 是基于 [flowsurface-rs/flowsurface](https://github.com/flowsurface-rs/flowsurface) 独立维护的衍生版本，与上游 Flowsurface 项目无隶属或背书关系。如遇问题请在本仓库提交 Issue，勿提交至上游仓库。

> [!CAUTION]
> **免责声明。** 本软件仅供研究与学习使用，任何内容均不构成投资建议。Aquanter 不提供经纪、托管、撮合或交易代理服务。实盘交易功能仅通过您自有的交易所 API 密钥在您本人的账户上执行，风险由您自行承担。

---

## Aquanter Surface 专属增强

以下功能均为本分支在上游 Flowsurface 基础上新增，所有上游原生能力均完整保留。

| 模块 | 核心特性 |
| --- | --- |
| **AI 市场分析** | 从活跃 K 线/足迹图提取多周期订单流快照，支持 9 类大模型（含本地 OpenAI 兼容接口）、方向评分、历史胜率追踪与图表关键位标注 |
| **本地 MCP 服务** | 内置 Streamable HTTP MCP 端点，供 Claude Code 等外部 AI Agent 读取实时图表、管理预警并排队下单（实单需应用内二次确认） |
| **一体化交易面板** | 合约下单与图表持仓/成交标注、拖拽改单，内置 Binance 测试网、全仓模拟盘、Binance 实盘（Beta）及本地事件合约模拟器 |
| **智能行情预警** | 支持触价、成交量异动与 K 线收盘触发，支持应用内弹窗、系统桌面通知与自动触发 AI 分析 |
| **订单流与 Pro 指标** | 跨交易所订单流聚合与基差修正、增强型足迹图、热力图撤单/吸收流动性墙统计、Delta 成交量分布及 8 个内置 Pro 指标 |
| **多语言与本地化** | 原生内置 **简体中文** 与 **English** 界面、完整 IANA 时区支持，独立数据目录并自动平滑迁移上游配置 |

### AI 市场分析与本地 MCP 服务

- **实时微观结构快照**：自动从当前 K 线/足迹图窗格采集价格结构、主动买卖 Delta、盘口深度、持仓量（OI）、强平压力及多周期上下文，提交大模型生成结构化方向研判。
- **9 类模型接入**：原生支持 **OpenAI**、**OpenRouter**、**DeepSeek**、**xAI (Grok)**、**Groq**、**Mistral**、**Anthropic**、**Gemini** 以及任意 **OpenAI 兼容接口**（如本地 Ollama）。所有 API Key 均安全保存在操作系统钥匙串（Keychain）中。
- **交易计划与图表叠加**：输出多空评分、置信度与信号有效期；可将支撑/阻力位及开仓区、止损、止盈目标直接绘制在图表上；历史记录自动追踪信号结果并支持按置信度筛选。
- **预警联动分析**：可配置在行情预警触发时自动执行 AI 研判。
- **内置本地 MCP 服务**：开启后在本地监听 Streamable HTTP 端点（默认 `http://127.0.0.1:47821/mcp`），采用本地随机生成的 Bearer Token（`mcp-token.txt`）及严格的 `Origin` 校验。外部 AI 客户端可读取实时订单流、切换品种与周期、管理预警并提交待确认订单（**所有订单均仅排队，必须经您在应用内手动确认后才会发送**）。

<details>
<summary><strong>查看 MCP 工具清单与快速接入命令</strong></summary>

在 **AI 分析** 面板设置中开启 MCP 服务，即可一键复制接入命令（以 Claude Code 为例）：

```bash
claude mcp add --transport http aquanter-surface http://127.0.0.1:47821/mcp \
  --header "Authorization: Bearer <your-local-mcp-token>"
```

| 类别 | 工具名称 |
| --- | --- |
| **图表与导航** | `list_charts`、`get_chart_snapshot`、`switch_symbol`、`set_timeframe` |
| **预警与历史** | `list_alerts`、`add_alert`、`remove_alert`、`get_alert_history`、`get_ai_history` |
| **交易控制 *(需手动开启)*** | `get_account`、`place_order` *（仅排队，需应用内确认）*、`close_position` *（仅排队，需应用内确认）* |

</details>

### 交易面板与事件合约

- **图表联动下单**：支持杠杆倍数、全仓/逐仓模式、风控比例与盈亏比计算，并在图表上直观绘制持仓线、挂单线（支持拖拽改价）及成交标记。
- **三种交易模式**：
  - **Binance 测试网** *（默认）* — 零风险测试交易所 API 下单与仓位流程。
  - **本地模拟盘** — 内置真实全仓强平计算与可自定义 Maker/Taker 手续费率。
  - **Binance 实盘 *(Beta)*** — 直连自有账户交易，支持逐笔下单前二次确认。
- **事件合约模拟器**：本地模拟二元看涨/看跌事件合约的开仓与结算，提供独立事件合约图表、胜负（W/L）图表徽章与统一历史筛选。

### 智能预警

- 支持对任意图表窗格配置 **价格触及**、**成交量变化** 与 **K 线收盘** 三类触发条件。
- 每条规则均可独立组合：应用内提示、系统桌面通知，以及自动触发 AI 市场分析。

### 订单流工具与 Pro 指标

- **跨交易所聚合**：在品种选择器中自由勾选多个交易所，将同一币种的订单流合并至单张图表，支持现货/合约基差修正。
- **足迹图增强**：支持自动步长（Auto Tick Size）、更大步长倍率、缩放较小时自动切换单行 Delta 展示、透明盘口叠加及底部汇总栏。
- **GPU 着色器热力图**：实时标记与统计 **撤单（Pulled）** 与 **吸收（Absorbed）** 流动性墙，并为热力图成交量分布新增 **Delta** 视图模式。
- **K 线增强**：跨窗格十字光标联动、最新价右侧留白防贴边、默认锚定的 Session / Anchored VWAP（含标准差通道），以及可调行数的手绘成交量分布（Volume Profile）。
- **新增内置 Pro 指标**：
  `pro-cvd` · `pro-open-interest` · `oi-delta-divergence` · `oi-flow-net` · `oi-weighted-delta` · `order-flow-bias` · `liquidation-pressure` · `stoch-rsi`

### 多语言、时区与稳定性

- **中英双语界面**：在 **设置（Settings）** 中随时切换 **简体中文** 与 **English**。
- **完整 IANA 时区**：不再局限于 UTC 与本地时间，支持任意 IANA 时区。
- **底层修复与缓存**：修复未发布 Binance 历史归档导致的拉取异常、改善永续合约深度断流问题，并新增小时级成交缓存。

<details>
<summary><strong>上游兼容性与首次启动迁移说明</strong></summary>

- **独立数据目录**：Aquanter Surface 使用独立的 `aquanter-surface/` 数据目录，不会影响原有 Flowsurface 安装。
- **首次启动自动迁移**：首次运行时会自动将上游 `flowsurface/` 目录中的设置、布局、自定义指标及 AI/预警/交易历史单次复制过来（不复制行情缓存）；系统钥匙串中已保存的 `flowsurface.*` API 密钥与代理/服务器密码也会同步复制至 `aquanter-surface.*`。
- **社区指标目录兼容**：完全兼容上游 `https://api.flowsurface.com` 社区指标目录。

</details>

---

## 核心平台能力

完整继承 Flowsurface 高性能订单流引擎：

- **四大专业窗格类型**
  - **K 线 / 足迹图（Candlestick / Footprint）**：支持足迹图、成交量分布、TPO 分布、大额成交（Big Trades）、可编程脚本指标与自定义 Tick 周期。详见 [指标系统](#指标系统) 与 [图表研究](#图表研究)。
  - **热力图（Heatmap / Historical DOM）**：基于实时成交与挂单深度渲染时间序列流动性热力图，支持自定义价格合并步长与采样周期。
  - **深度阶梯（DOM / Ladder）**：按聚合价位同步展示实时订单簿深度、近期成交量与挂单追踪（Chase Tracker）。
  - **逐笔成交（Time & Sales）**：实时滚动成交流与多空占比进度条，支持跨品种合并显示。
- **专业工作流体验**：多布局持久化、图表预设、可编辑主题与调色板（含默认 `aquanter_dark` 暗色主题）、实时成交流音效，以及 macOS / Linux 多窗口与多显示器支持。[\*](#平台说明)

---

## 行情与历史数据

- **实时行情**：逐笔成交、盘口深度与 K 线均通过各交易所 WebSocket 实时推送（**Binance**、**Bybit**、**Hyperliquid**、**OKX**、**MEXC**）。
- **历史 K 线、持仓量与币种统计**：无论回填模式如何，均直接通过交易所 REST API 获取。
- **历史逐笔成交回填**：可在 **设置 → 网络（Settings → Network）** 中按需开启时间周期 K 线可见范围的历史成交回填：

| 模式 | 适用范围 | 工作方式 |
| --- | --- | --- |
| **关闭（Off）** | 所有交易所 | 仅接收实时 WebSocket 推送，不拉取历史逐笔成交。 |
| **交易所（Exchange）** | 仅 Binance *（现货、U 本位、币本位）* | 直接从 Binance 公共 REST API 与归档镜像（[data.binance.vision](https://data.binance.vision/)）获取。按日归档自动缓存至本地磁盘；日内区间采用分页限速拉取。 |
| **自建服务（Server）** | 所有支持交易所 | 从提供 `GET /trades.arrow` 协议的服务器拉取（参考实现：基于 DuckDB 的 [`flowsurface-server`](https://github.com/flowsurface-rs/server)，详见 [接口说明](https://github.com/flowsurface-rs/server#get-tradesarrow)）。 |

---

## 指标系统

K 线图表已内置 [核心与 Pro 指标](data/indicators/README.md)，同时支持通过社区目录或本地脚本扩展。

- **社区目录浏览器**：打开图表窗格右侧的 **指标（Indicators）** 栏并点击 **+**，即可浏览来自 `https://api.flowsurface.com` 的社区指标清单（构建自 [indicators 仓库](https://github.com/flowsurface-rs/indicators/tree/main/sources)）。安装时自动校验文件哈希并在本地编译。
- **手动安装**：通过 **设置 → 打开数据目录**，将 `.ind` 脚本放入 `indicators/` 目录并重启应用。
  - 数据目录环境变量覆盖：`$AQUANTER_SURFACE_DATA_PATH` *（默认位于各平台应用数据目录下的 `aquanter-surface/`）*
  - 指标目录环境变量覆盖：`$AQUANTER_SURFACE_INDICATORS_PATH`
- **编写自定义指标**：请参阅 [指标脚本语言文档](indicator-engine/LANGUAGE.md) 与 [CLI 开发工作流](indicator-engine/README.md#cli)。

## 图表研究

使用足迹图需在窗格设置中启用 **成交数据（Trade data）** 并放大至足够显示买卖列宽；历史成交回填可在 **设置 → 网络** 中按需配置。

<details>
<summary><strong>分布数据源与图表研究细节说明</strong></summary>

- **单一数据源规则**：单个窗格使用 **_基于 K 线（candle-based）_** 或 **_基于逐笔成交（trade-based）_** 中的一种分布数据源。同源研究可共存（一个可见范围分布、一个周期分布、一个 TPO）；`Big Trades` 仅依赖成交数据且相互独立。
- **基于 K 线的研究**：通过更小周期 K 线近似估算（`2h` 以下用 `1m`、`4h` 以下用 `3m`、`12h` 以下用 `5m`，更高周期用 `15m`）。成交量按单根 K 线高低区间分摊，并在缺少主动买卖拆分时按 `close >= open` 归为买量，否则归为卖量。
- **基于逐笔成交的研究**：直接使用真实逐笔成交计算，精度更高，但需要成交数据（及可选回填）并消耗更多计算资源。
- **TPO 锚点**：统一按 UTC 锚定；初始平衡区间（IB）取分布起始后的首个 1 小时（周/月级分布同理）。
- **大额成交（Big Trades）**：按计价币种名义价值过滤，圆环用于归并短时间内连续触发的大单。

</details>

---

## 安装与源码构建

目前暂未发布预编译安装包，请直接从源码编译运行：

### 环境要求

- [Rust 工具链](https://www.rust-lang.org/tools/install)（Edition 2024）
- [Git](https://git-scm.com/)
- 系统依赖：
  - **Windows**：无需额外系统依赖
  - **macOS**：安装 Xcode 命令行工具（`xcode-select --install`）
  - **Linux**：
    - Debian / Ubuntu：`sudo apt install build-essential pkg-config libasound2-dev`
    - Arch Linux：`sudo pacman -S base-devel alsa-lib`
    - Fedora：`sudo dnf install gcc make alsa-lib-devel`

### 编译并运行

```bash
git clone https://github.com/aquanter-labs/aquanter-surface.git
cd aquanter-surface

cargo build --release
cargo run --release
```

### 平台说明

<details open>
<summary><strong>Windows</strong></summary>

> [!WARNING]
> 受 `iced` 底层 `winit` 后端的一个 [重绘问题](https://github.com/rust-windowing/winit/issues/3648) 影响，Windows 平台暂禁用多窗口弹出功能。

</details>

---

## 隐私说明

Aquanter Surface **不包含任何遥测、行为分析或账号系统**。AI、交易、MCP 与代理功能仅与您显式配置的服务通信。完整网络访问清单与本地存储细节请参阅 [PRIVACY.md](PRIVACY.md)。

## 致谢

- **上游项目**：感谢 akenshaw 及社区贡献者打造的 [Flowsurface](https://github.com/flowsurface-rs/flowsurface)
- **上游 Windows 代码签名**：[SignPath.io](https://about.signpath.io/) 与 [SignPath Foundation](https://signpath.org/)
- **产品与架构灵感**：[Kraken Desktop](https://www.kraken.com/desktop)（原 Cryptowatch）与开源 IRC 客户端 [Halloy](https://github.com/squidowl/halloy)
- **GUI 框架**：[iced](https://github.com/iced-rs/iced)

## 开源协议

Aquanter Surface 作为 Flowsurface 的衍生版本，沿用 [GPL-3.0-or-later](LICENSE) 协议开源。工作区内各子组件遵循各自原有协议：

| 组件 | 开源协议 |
| --- | --- |
| 主程序、数据 crate 与 [内置指标](data/indicators/README.md) | [GPL-3.0-or-later](LICENSE) |
| 指标引擎与 CLI 工具（`aquanter-indicator`） | [Apache-2.0](indicator-engine/LICENSE) |
| [社区指标目录](https://github.com/flowsurface-rs/indicators) 及文档 | [Apache-2.0](https://github.com/flowsurface-rs/indicators/blob/main/LICENSE) |
| 交易所适配器（`aquanter-surface-exchange`） | [MIT](exchange/LICENSE) |

代码贡献遵循所修改组件对应的协议；如需提交社区指标，请前往 [indicators 仓库](https://github.com/flowsurface-rs/indicators/blob/main/CONTRIBUTING.md)。
