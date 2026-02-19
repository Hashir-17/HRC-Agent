use linemux::MuxedLines;
use tokio::sync::broadcast;
use warp::Filter;
use std::time::Duration;
use sysinfo::System;
use futures_util::{StreamExt, SinkExt};
use serde_json::json;

async fn handle_client(ws: warp::ws::WebSocket, mut rx: broadcast::Receiver<String>) {
    let (mut ws_tx, _) = ws.split();
    while let Ok(msg) = rx.recv().await {
        // Send the message to the connected client (Flutter/Curl)
        if ws_tx.send(warp::ws::Message::text(msg)).await.is_err() {
            break; 
        }
    }
}

#[tokio::main]
async fn main() {
    // We use a broadcast channel so multiple clients (like your laptop and a tablet) 
    // can see the same live data simultaneously.
    let (tx, _rx) = broadcast::channel(100);

    // --- TASK 1: ODOO LOG MONITORING ---
    let log_tx = tx.clone();
    tokio::spawn(async move {
        let mut lines = MuxedLines::new().expect("Failed to init log monitor");
        // Ensure this path matches your Odoo config
        if let Err(e) = lines.add_file("/var/log/odoo/odoo-server.log").await {
            eprintln!("Log Error: Could not read Odoo log file: {}", e);
        };
        
        while let Ok(Some(line)) = lines.next_line().await {
            let data = json!({
                "type": "log",
                "source": "odoo",
                "content": line.line()
            }).to_string();
            let _ = log_tx.send(data);
        }
    });

    // --- TASK 2: SYSTEM METRICS (CPU + RAM) ---
    let metrics_tx = tx.clone();
    tokio::spawn(async move {
        let mut sys = System::new_all();
        loop {
            sys.refresh_all();
            
            let cpu = sys.global_cpu_info().cpu_usage();
            // sysinfo returns bytes, we convert to MB for easier reading
            let ram_used = sys.used_memory() / 1024 / 1024;
            let ram_total = sys.total_memory() / 1024 / 1024;
            
            let data = json!({
                "type": "metric",
                "cpu": cpu,
                "ram_used_mb": ram_used,
                "ram_total_mb": ram_total,
                "region": "Dubai"
            }).to_string();

            let _ = metrics_tx.send(data);
            
            // Collect data every 2 seconds to keep it "live" but low overhead
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    });

    // --- TASK 3: WEBSOCKET SERVER ---
    let routes = warp::path("ws")
        .and(warp::ws())
        .map(move |ws: warp::ws::Ws| {
            let rx = tx.subscribe();
            ws.on_upgrade(move |socket| handle_client(socket, rx))
        });

    println!("🚀 HRC Agent Online | Dubai Region | Port 3030");
    warp::serve(routes).run(([0, 0, 0, 0], 3030)).await;
}
