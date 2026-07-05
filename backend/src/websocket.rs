use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::json;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use tracing::{debug, error, info, warn};
use uuid::Uuid;
use crate::services::AppState;

const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(30);
const CLIENT_TIMEOUT: Duration = Duration::from_secs(60);

pub async fn order_websocket(
    req: HttpRequest,
    stream: web::Payload,
    path: web::Path<Uuid>,
    _state: web::Data<AppState>,
) -> Result<HttpResponse, actix_web::Error> {
    let order_id = path.into_inner();
    let (response, mut session, mut msg_stream) = actix_ws::handle(&req, stream)?;

    info!("WebSocket connection for order: {}", order_id);

    actix_web::rt::spawn(async move {
        let mut last_heartbeat = Instant::now();
        let (_tx, mut rx) = mpsc::channel::<String>(100);

        let _ = session.text(json!({"type": "connected", "order_id": order_id, "message": "Subscribed"}).to_string()).await;

        loop {
            tokio::select! {
                Some(Ok(msg)) = msg_stream.next() => {
                    match msg {
                        actix_ws::Message::Text(text) => {
                            if let Ok(data) = serde_json::from_str::<serde_json::Value>(&text) {
                                if data.get("type").and_then(|t| t.as_str()) == Some("ping") {
                                    let _ = session.text(json!({"type": "pong"}).to_string()).await;
                                }
                            }
                            last_heartbeat = Instant::now();
                        }
                        actix_ws::Message::Ping(bytes) => { let _ = session.pong(&bytes).await; last_heartbeat = Instant::now(); }
                        actix_ws::Message::Pong(_) => { last_heartbeat = Instant::now(); }
                        actix_ws::Message::Close(reason) => { info!("WS closed: {:?}", reason); break; }
                        _ => {}
                    }
                }
                Some(msg) = rx.recv() => {
                    if let Err(e) = session.text(msg).await { error!("WS send error: {}", e); break; }
                }
                _ = tokio::time::sleep(HEARTBEAT_INTERVAL) => {
                    if last_heartbeat.elapsed() > CLIENT_TIMEOUT { warn!("WS heartbeat timeout"); break; }
                    let _ = session.text(json!({"type": "ping"}).to_string()).await;
                }
            }
        }
        let _ = session.close(None).await;
    });

    Ok(response)
}

pub async fn broadcast_order_update(
    redis: &mut redis::aio::Connection,
    order_id: Uuid,
    status: &str,
    data: serde_json::Value,
) -> Result<(), Box<dyn std::error::Error>> {
    let message = json!({"type": "order_update", "order_id": order_id, "status": status, "data": data, "timestamp": chrono::Utc::now().to_rfc3339()}).to_string();
    redis::cmd("PUBLISH").arg(format!("order:{}", order_id)).arg(&message).query_async::<_, i64>(redis).await?;
    Ok(())
}

pub async fn broadcast_driver_location(
    redis: &mut redis::aio::Connection,
    order_id: Uuid,
    latitude: f64,
    longitude: f64,
) -> Result<(), Box<dyn std::error::Error>> {
    let message = json!({"type": "driver_location", "order_id": order_id, "location": {"lat": latitude, "lng": longitude}, "timestamp": chrono::Utc::now().to_rfc3339()}).to_string();
    redis::cmd("PUBLISH").arg(format!("order:{}", order_id)).arg(&message).query_async::<_, i64>(redis).await?;
    Ok(())
}
