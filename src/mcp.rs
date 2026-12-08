//! Local MCP server (Streamable HTTP, JSON responses only) so external AI
//! clients can read charts, manage alerts, switch symbols and queue orders.
//!
//! The HTTP side runs on its own thread; every tool call is forwarded to the
//! iced update loop as a [`Request`] and answered from there.

use iced::Subscription;
use iced::futures::channel::mpsc;
use serde_json::{Value, json};
use std::time::Duration;

const TOKEN_FILE: &str = "mcp-token.txt";

/// Last server state for the AI panel; written by the server thread.
static STATUS: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

pub fn status() -> String {
    STATUS
        .lock()
        .map(|status| status.clone())
        .unwrap_or_default()
}

fn set_status(status: String) {
    if let Ok(mut current) = STATUS.lock() {
        *current = status;
    }
}

#[derive(Debug, Clone)]
pub struct Request {
    pub tool: String,
    pub args: Value,
    pub reply: std::sync::mpsc::SyncSender<Result<Value, String>>,
}

pub fn subscription(port: u16) -> Subscription<Request> {
    Subscription::run_with(port, |port| serve(*port))
}

/// Bearer token clients must send; created on first use.
pub fn token() -> std::io::Result<String> {
    let path = data::data_path(Some(TOKEN_FILE));
    if let Ok(token) = std::fs::read_to_string(&path)
        && !token.trim().is_empty()
    {
        return Ok(token.trim().to_string());
    }
    let token = uuid::Uuid::new_v4().simple().to_string();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, &token)?;
    Ok(token)
}

pub fn setup_command(port: u16) -> Result<String, String> {
    let token = token().map_err(|error| error.to_string())?;
    Ok(format!(
        "claude mcp add --transport http aquanter-surface http://127.0.0.1:{port}/mcp --header \"Authorization: Bearer {token}\""
    ))
}

fn serve(port: u16) -> mpsc::Receiver<Request> {
    let (sender, receiver) = mpsc::channel(32);
    std::thread::spawn(move || {
        let addr = format!("127.0.0.1:{port}");
        // A previous server on this port may still be shutting down (up to 1s).
        let server = (0..3).find_map(|attempt| {
            if attempt > 0 {
                std::thread::sleep(Duration::from_secs(1));
            }
            tiny_http::Server::http(&addr).ok()
        });
        let started = token()
            .map_err(|error| error.to_string())
            .and_then(|token| {
                let server = server.ok_or_else(|| format!("Port {port} is in use."))?;
                log::info!("MCP server listening on http://{addr}/mcp");
                set_status(format!("Listening on http://{addr}/mcp"));
                run(&server, &token, sender)
            });
        // A clean stop (MCP turned off) leaves the status to the next server.
        if let Err(error) = started {
            log::error!("MCP server stopped: {error}");
            set_status(error);
        }
    });
    receiver
}

fn run(
    server: &tiny_http::Server,
    token: &str,
    mut sender: mpsc::Sender<Request>,
) -> Result<(), String> {
    // The subscription drops the receiver when MCP is turned off.
    while !sender.is_closed() {
        let Some(mut request) = server
            .recv_timeout(Duration::from_secs(1))
            .map_err(|error| error.to_string())?
        else {
            continue;
        };
        let (status, body) = respond(&mut request, token, &mut sender);
        let mut response = tiny_http::Response::from_string(body).with_status_code(status);
        if status == 200 {
            response.add_header(
                tiny_http::Header::from_bytes("Content-Type", "application/json")
                    .expect("static header"),
            );
        }
        let _ = request.respond(response);
    }
    Ok(())
}

fn header<'a>(request: &'a tiny_http::Request, name: &str) -> Option<&'a str> {
    request
        .headers()
        .iter()
        .find(|header| header.field.as_str().as_str().eq_ignore_ascii_case(name))
        .map(|header| header.value.as_str())
}

fn respond(
    request: &mut tiny_http::Request,
    token: &str,
    sender: &mut mpsc::Sender<Request>,
) -> (u16, String) {
    if request.url() != "/mcp" {
        return (404, String::new());
    }
    // Browsers send Origin; only local pages may talk to us (DNS rebinding).
    if let Some(origin) = header(request, "Origin")
        && !["http://127.0.0.1", "http://localhost"]
            .iter()
            .any(|allowed| origin.starts_with(allowed))
    {
        return (403, String::new());
    }
    if header(request, "Authorization") != Some(&format!("Bearer {token}")) {
        return (401, String::new());
    }
    if *request.method() != tiny_http::Method::Post {
        // No server-initiated SSE stream.
        return (405, String::new());
    }
    let mut body = String::new();
    if request.as_reader().read_to_string(&mut body).is_err() {
        return (400, String::new());
    }
    let Ok(message) = serde_json::from_str::<Value>(&body) else {
        return (200, rpc_error(Value::Null, -32700, "Parse error"));
    };
    let Some(id) = message.get("id").cloned() else {
        // Notification (e.g. notifications/initialized).
        return (202, String::new());
    };
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    let result = match message.get("method").and_then(Value::as_str) {
        Some("initialize") => json!({
            "protocolVersion": params
                .get("protocolVersion")
                .cloned()
                .unwrap_or_else(|| json!("2025-06-18")),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "aquanter-surface", "version": env!("CARGO_PKG_VERSION") },
            "instructions": "Live crypto order-flow charts from Aquanter Surface. Call list_charts first to get pane ids. Orders are only queued; the user must confirm each one in the app.",
        }),
        Some("ping") => json!({}),
        Some("tools/list") => json!({ "tools": tools() }),
        Some("tools/call") => {
            let tool = params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            let outcome = call(sender, tool, args);
            let (text, is_error) = match outcome {
                Ok(value) => (
                    serde_json::to_string_pretty(&value).unwrap_or_default(),
                    false,
                ),
                Err(error) => (error, true),
            };
            json!({ "content": [{ "type": "text", "text": text }], "isError": is_error })
        }
        _ => return (200, rpc_error(id, -32601, "Method not found")),
    };
    (
        200,
        json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string(),
    )
}

fn call(sender: &mut mpsc::Sender<Request>, tool: String, args: Value) -> Result<Value, String> {
    let (reply, response) = std::sync::mpsc::sync_channel(1);
    sender
        .try_send(Request { tool, args, reply })
        .map_err(|_| "Aquanter Surface is busy; retry.".to_string())?;
    response
        .recv_timeout(Duration::from_secs(15))
        .map_err(|_| "Aquanter Surface did not answer in time.".to_string())?
}

fn rpc_error(id: Value, code: i32, message: &str) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }).to_string()
}

fn tools() -> Value {
    let pane = json!({ "type": "string", "description": "pane_id from list_charts" });
    json!([
        {
            "name": "list_charts",
            "description": "List the Kline/Footprint charts in the active layout with pane ids and live prices.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "get_chart_snapshot",
            "description": "Market snapshot of one chart: recent bars with order flow (delta, buy/sell volume), order-book depth, liquidations, open interest and derived features, plus higher-timeframe context from other charts of the same symbol. Bars are columnar: each row's fields are named by bar_columns; depth sides are [price, quantity] pairs.",
            "inputSchema": { "type": "object", "properties": { "pane_id": pane } }
        },
        {
            "name": "switch_symbol",
            "description": "Switch a chart (and the panes linked to it) to another symbol on the same exchange, e.g. ETHUSDT.",
            "inputSchema": {
                "type": "object",
                "properties": { "pane_id": pane, "symbol": { "type": "string" } },
                "required": ["pane_id", "symbol"]
            }
        },
        {
            "name": "set_timeframe",
            "description": "Change a Kline chart's timeframe.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "pane_id": pane,
                    "timeframe": { "type": "string", "enum": ["1m", "3m", "5m", "15m", "30m", "1h", "2h", "4h", "12h", "1d"] }
                },
                "required": ["pane_id", "timeframe"]
            }
        },
        {
            "name": "list_alerts",
            "description": "List alert rules and the panes alerts can be attached to.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "add_alert",
            "description": "Add an alert rule on a chart pane.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "pane_id": pane,
                    "trigger": { "type": "string", "enum": ["price_touches", "volume_change", "bar_close"] },
                    "value": { "type": "number", "description": "price, volume change percent, or bar minutes" },
                    "system_notification": { "type": "boolean", "default": true },
                    "ai_analysis": { "type": "boolean", "default": false, "description": "Run the in-app AI analysis when it fires" }
                },
                "required": ["pane_id", "trigger", "value"]
            }
        },
        {
            "name": "remove_alert",
            "description": "Remove an alert rule by id.",
            "inputSchema": { "type": "object", "properties": { "id": { "type": "integer" } }, "required": ["id"] }
        },
        {
            "name": "get_alert_history",
            "description": "Recently triggered alerts, newest last.",
            "inputSchema": { "type": "object", "properties": { "limit": { "type": "integer", "default": 50 } } }
        },
        {
            "name": "get_ai_history",
            "description": "Past in-app AI analyses with their signals and recorded outcomes, newest last.",
            "inputSchema": { "type": "object", "properties": { "limit": { "type": "integer", "default": 20 } } }
        },
        {
            "name": "get_account",
            "description": "Trading panel account: balances, positions, open orders. Requires MCP trading to be enabled.",
            "inputSchema": { "type": "object", "properties": { "symbol": { "type": "string", "description": "Use the trading panel that trades this symbol" } } }
        },
        {
            "name": "place_order",
            "description": "Queue an order in the trading panel. It is NOT sent until the user confirms it in the app. The symbol must be shown on a chart.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "symbol": { "type": "string" },
                    "side": { "type": "string", "enum": ["buy", "sell"] },
                    "quantity": { "type": "number" },
                    "order_type": { "type": "string", "enum": ["market", "limit"], "default": "market" },
                    "price": { "type": "number", "description": "Required for limit orders" },
                    "stop_loss": { "type": "number" },
                    "take_profit": { "type": "number" },
                    "reduce_only": { "type": "boolean", "default": false }
                },
                "required": ["symbol", "side", "quantity"]
            }
        },
        {
            "name": "close_position",
            "description": "Queue closing the open position for a symbol. Not sent until the user confirms it in the app.",
            "inputSchema": { "type": "object", "properties": { "symbol": { "type": "string" } }, "required": ["symbol"] }
        }
    ])
}

/// Runs one tool call on the UI thread.
pub fn handle(
    app: &mut crate::Flowsurface,
    tool: &str,
    args: &Value,
) -> (Result<Value, String>, iced::Task<crate::Message>) {
    let main_window = app.main_window.id;
    let result = match tool {
        "list_charts" => Ok(app
            .active_dashboard()
            .trading_sources(main_window)
            .into_iter()
            .map(|source| {
                json!({
                    "pane_id": source.pane_id,
                    "label": source.label,
                    "symbol": source.symbol,
                    "latest_price": source.latest_price,
                    "best_bid": source.best_bid,
                    "best_ask": source.best_ask,
                })
            })
            .collect()),
        "get_chart_snapshot" => pane_id(args).and_then(|pane| {
            let (short_bars, long_bars) = app.ai_agent.bar_limits();
            match app.active_dashboard().analysis_snapshot(
                main_window,
                pane,
                short_bars,
                long_bars,
                false,
            ) {
                None => Err("No Kline chart in the active layout.".to_string()),
                Some(bundle) => bundle.map(|bundle| crate::ai::compact_bundle(&bundle)),
            }
        }),
        "switch_symbol" => return switch_symbol(app, args),
        "set_timeframe" => return set_timeframe(app, args),
        "list_alerts" => Ok(app.alerts.mcp_rules()),
        "add_alert" => add_alert(app, args),
        "remove_alert" => match args.get("id").and_then(Value::as_u64) {
            Some(id) if app.alerts.config().rules.iter().any(|rule| rule.id == id) => {
                app.alerts.update(crate::alerts::Message::Remove(id));
                Ok(json!({ "removed": id }))
            }
            _ => Err("Unknown alert id.".to_string()),
        },
        "get_alert_history" => Ok(app.alerts.mcp_history(limit(args, 50))),
        "get_ai_history" => Ok(app.ai_agent.mcp_history(limit(args, 20))),
        "get_account" | "place_order" | "close_position" => {
            if !app.ai_agent.mcp_trading() {
                Err("Trading tools are disabled. The user can enable \"Allow MCP trading\" in the AI panel.".to_string())
            } else {
                let symbol = args.get("symbol").and_then(Value::as_str);
                match app.active_dashboard_mut().trader_mut(main_window, symbol) {
                    None => Err(match symbol {
                        Some(symbol) => {
                            format!("No trading panel in the active layout trades {symbol}.")
                        }
                        None => "No trading panel in the active layout.".to_string(),
                    }),
                    Some(trader) => match tool {
                        "get_account" => Ok(trader.mcp_account()),
                        "place_order" => trader
                            .mcp_place_order(args)
                            .map(|status| json!({ "status": status })),
                        _ => str_arg(args, "symbol")
                            .and_then(|symbol| trader.mcp_close_position(symbol))
                            .map(|status| json!({ "status": status })),
                    },
                }
            }
        }
        _ => Err(format!("Unknown tool: {tool}")),
    };
    (result, iced::Task::none())
}

fn switch_symbol(
    app: &mut crate::Flowsurface,
    args: &Value,
) -> (Result<Value, String>, iced::Task<crate::Message>) {
    let main_window = app.main_window.id;
    let found = (|| {
        let pane = pane_id(args)?.ok_or("pane_id is required.")?;
        let symbol = str_arg(args, "symbol")?;
        let current = app
            .active_dashboard_mut()
            .focus_pane_by_uuid(main_window, pane)
            .ok_or("That pane has no market loaded.")?;
        app.sidebar
            .tickers_info()
            .iter()
            .find_map(|(ticker, info)| {
                (ticker.exchange == current.ticker.exchange
                    && (ticker.to_string().eq_ignore_ascii_case(symbol)
                        || ticker
                            .display_symbol_and_type()
                            .0
                            .eq_ignore_ascii_case(symbol)))
                .then_some(*info)
                .flatten()
            })
            .ok_or_else(|| format!("{symbol} not found on {:?}.", current.ticker.exchange))
    })();
    match found {
        Err(error) => (Err(error), iced::Task::none()),
        Ok(info) => {
            let data_sources = std::sync::Arc::clone(&app.data_sources);
            let task = app.active_dashboard_mut().switch_tickers_in_group(
                &data_sources,
                main_window,
                info,
            );
            (
                Ok(json!({ "switched_to": info.ticker.to_string() })),
                app.map_dashboard_task(task, None),
            )
        }
    }
}

fn set_timeframe(
    app: &mut crate::Flowsurface,
    args: &Value,
) -> (Result<Value, String>, iced::Task<crate::Message>) {
    let main_window = app.main_window.id;
    let parsed = (|| {
        let pane = pane_id(args)?.ok_or("pane_id is required.")?;
        let name = str_arg(args, "timeframe")?;
        let timeframe = exchange::Timeframe::KLINE
            .into_iter()
            .find(|timeframe| timeframe.to_string().eq_ignore_ascii_case(name))
            .ok_or_else(|| format!("Unsupported timeframe: {name}"))?;
        Ok::<_, String>((pane, timeframe))
    })();
    let (pane, timeframe) = match parsed {
        Ok(parsed) => parsed,
        Err(error) => return (Err(error), iced::Task::none()),
    };
    let data_sources = std::sync::Arc::clone(&app.data_sources);
    match app.active_dashboard_mut().set_pane_basis(
        &data_sources,
        main_window,
        pane,
        data::chart::Basis::Time(timeframe),
    ) {
        None => (Err("Pane not found.".to_string()), iced::Task::none()),
        Some(task) => (
            Ok(json!({ "timeframe": timeframe.to_string() })),
            app.map_dashboard_task(task, None),
        ),
    }
}

fn add_alert(app: &mut crate::Flowsurface, args: &Value) -> Result<Value, String> {
    use data::config::alerts::{AlertActions, AlertTrigger};
    let pane = pane_id(args)?.ok_or("pane_id is required.")?;
    let value = args
        .get("value")
        .and_then(Value::as_f64)
        .filter(|value| value.is_finite() && *value > 0.0)
        .ok_or("value must be a positive number.")?
        .to_string();
    let trigger = match str_arg(args, "trigger")? {
        "price_touches" => AlertTrigger::PriceTouches { price: value },
        "volume_change" => AlertTrigger::VolumeChange { percent: value },
        "bar_close" => AlertTrigger::BarClose { minutes: value },
        other => return Err(format!("Unknown trigger: {other}")),
    };
    let flag = |name, default| args.get(name).and_then(Value::as_bool).unwrap_or(default);
    let actions = AlertActions {
        ai_analysis: flag("ai_analysis", false),
        system_notification: flag("system_notification", true),
    };
    let id = app.alerts.add_rule(pane, trigger, actions)?;
    Ok(json!({ "id": id }))
}

fn str_arg<'a>(args: &'a Value, name: &str) -> Result<&'a str, String> {
    args.get(name)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| format!("{name} is required."))
}

fn pane_id(args: &Value) -> Result<Option<uuid::Uuid>, String> {
    match args.get("pane_id").and_then(Value::as_str) {
        None => Ok(None),
        Some(id) => uuid::Uuid::parse_str(id)
            .map(Some)
            .map_err(|_| format!("Invalid pane_id: {id}")),
    }
}

fn limit(args: &Value, default: usize) -> usize {
    args.get("limit")
        .and_then(Value::as_u64)
        .map_or(default, |limit| limit as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_schemas_are_objects_with_unique_names() {
        let tools = tools();
        let tools = tools.as_array().unwrap();
        let mut names = std::collections::HashSet::new();
        for tool in tools {
            assert!(names.insert(tool["name"].as_str().unwrap()));
            assert_eq!(tool["inputSchema"]["type"], "object");
        }
    }

    fn post(addr: std::net::SocketAddr, auth: &str, body: &str) -> (u16, Value) {
        use std::io::{Read, Write};
        let mut stream = std::net::TcpStream::connect(addr).unwrap();
        write!(
            stream,
            "POST /mcp HTTP/1.1\r\nHost: {addr}\r\nAuthorization: {auth}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        let status = response[9..12].parse().unwrap();
        let body = response.split("\r\n\r\n").nth(1).unwrap_or_default();
        (status, serde_json::from_str(body).unwrap_or(Value::Null))
    }

    #[test]
    fn serves_json_rpc_and_forwards_tool_calls() {
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let addr = server.server_addr().to_ip().unwrap();
        let (sender, mut receiver) = mpsc::channel(4);
        std::thread::spawn(move || run(&server, "secret", sender));
        // Fake UI loop: echo the tool name back.
        std::thread::spawn(move || {
            while let Some(request) =
                iced::futures::executor::block_on(iced::futures::StreamExt::next(&mut receiver))
            {
                let _ = request.reply.send(Ok(json!({ "tool": request.tool })));
            }
        });
        let ok = "Bearer secret";

        assert_eq!(post(addr, "Bearer wrong", "{}").0, 401);
        let (status, init) = post(
            addr,
            ok,
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#,
        );
        assert_eq!(status, 200);
        assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(
            post(
                addr,
                ok,
                r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#
            )
            .0,
            202
        );
        let (_, list) = post(
            addr,
            ok,
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        );
        assert!(list["result"]["tools"].as_array().unwrap().len() > 5);
        let (_, called) = post(
            addr,
            ok,
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"list_charts","arguments":{}}}"#,
        );
        assert_eq!(called["result"]["isError"], false);
        assert!(
            called["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("list_charts")
        );
    }
}
