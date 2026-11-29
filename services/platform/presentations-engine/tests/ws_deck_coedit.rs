//! PAPER-01 — Pres WS co-edit smoke (≥2 peers, fan-out).

use std::net::SocketAddr;

use era_presentations_engine::auth::Claims;
use era_presentations_engine::model::ErapDeck;
use era_presentations_engine::server::{self, AppState};
use futures_util::{SinkExt, StreamExt};
use jsonwebtoken::{encode, EncodingKey, Header};
use tokio::net::TcpListener;
use tokio_tungstenite::{connect_async, tungstenite::Message};

const JWT_SECRET: &[u8] = b"s";

fn token(sub: &str) -> String {
    let claims = Claims {
        sub: sub.into(),
        tenant_id: "t1".into(),
        email: format!("{sub}@x"),
        exp: 4102444800,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(JWT_SECRET),
    )
    .unwrap()
}

async fn drain_hello(
    ws: &mut (impl StreamExt<Item = Result<Message, tokio_tungstenite::tungstenite::Error>> + Unpin),
) {
    for _ in 0..4 {
        match tokio::time::timeout(std::time::Duration::from_millis(400), ws.next()).await {
            Ok(Some(Ok(Message::Text(t)))) => {
                let text = t.to_string();
                if text.contains("sync_mode") || text.contains("presence") {
                    continue;
                }
                // Unexpected early payload — leave for caller via re-send not possible; ignore.
            }
            _ => break,
        }
    }
}

async fn recv_text_skip_hello(
    ws: &mut (impl StreamExt<Item = Result<Message, tokio_tungstenite::tungstenite::Error>> + Unpin),
) -> String {
    loop {
        let msg = tokio::time::timeout(std::time::Duration::from_secs(3), ws.next())
            .await
            .expect("ws recv timeout")
            .expect("ws closed")
            .expect("ws error");
        let text = match msg {
            Message::Text(t) => t.to_string(),
            other => panic!("expected text, got {other:?}"),
        };
        if text.contains("\"type\":\"presence\"") || text.contains("\"type\":\"sync_mode\"") {
            continue;
        }
        return text;
    }
}

#[tokio::test]
async fn ws_two_peers_fanout_set_frame_text() {
    std::env::set_var("ERA_PRES_FLUSH_DEBOUNCE_MS", "50");
    let mut deck = ErapDeck::empty();
    deck.tenant_id = "t1".into();
    deck.name = "coedit.erap".into();
    deck.slides[0].id = "s1".into();
    let slide_id = deck.slides[0].id.clone();

    let state = AppState::new("http://127.0.0.1:1".into(), true, JWT_SECRET.to_vec());
    state
        .decks
        .lock()
        .await
        .insert("deck-1".into(), deck);

    let app = server::router(state);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let tok_a = token("u-a");
    let tok_b = token("u-b");
    let ws_a = format!("ws://{addr}/api/v1/presentations/deck-1/sync?access_token={tok_a}");
    let ws_b = format!("ws://{addr}/api/v1/presentations/deck-1/sync?access_token={tok_b}");
    let (mut a, _) = connect_async(&ws_a).await.expect("connect a");
    let (mut b, _) = connect_async(&ws_b).await.expect("connect b");

    drain_hello(&mut a).await;
    drain_hello(&mut b).await;

    let op = serde_json::json!({
        "type": "set_frame_text",
        "slide_id": slide_id,
        "frame": "title",
        "text": "Co-edit Hello"
    });
    a.send(Message::Text(op.to_string().into()))
        .await
        .unwrap();

    let ack = recv_text_skip_hello(&mut a).await;
    assert_eq!(ack, "ack");

    let peer = recv_text_skip_hello(&mut b).await;
    assert!(
        peer.contains("Co-edit Hello") || peer.contains("set_frame_text"),
        "peer B must see fan-out: {peer}"
    );
    assert!(
        peer.contains("\"sync_class\":\"A\"") || peer.contains("fan-out"),
        "envelope should carry class/mode: {peer}"
    );
}

#[tokio::test]
async fn ws_sync_unauth_without_token() {
    let state = AppState::new("http://127.0.0.1:1".into(), true, JWT_SECRET.to_vec());
    let app = server::router(state);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    let url = format!("ws://{addr}/api/v1/presentations/deck-x/sync");
    let err = connect_async(&url).await;
    assert!(err.is_err(), "WS without token must fail");
}

#[tokio::test]
async fn ws_presence_slide_relay() {
    let mut deck = ErapDeck::empty();
    deck.tenant_id = "t1".into();
    deck.slides[0].id = "s1".into();
    let state = AppState::new("http://127.0.0.1:1".into(), true, JWT_SECRET.to_vec());
    state.decks.lock().await.insert("deck-p".into(), deck);

    let app = server::router(state);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let tok_a = token("u-a");
    let tok_b = token("u-b");
    let (mut a, _) = connect_async(format!(
        "ws://{addr}/api/v1/presentations/deck-p/sync?access_token={tok_a}"
    ))
    .await
    .unwrap();
    let (mut b, _) = connect_async(format!(
        "ws://{addr}/api/v1/presentations/deck-p/sync?access_token={tok_b}"
    ))
    .await
    .unwrap();
    drain_hello(&mut a).await;
    drain_hello(&mut b).await;

    a.send(Message::Text(
        serde_json::json!({"type":"presence_slide","slide_id":"s1"})
            .to_string()
            .into(),
    ))
    .await
    .unwrap();

    let mut found = false;
    for _ in 0..8 {
        let text = recv_text_skip_hello(&mut b).await;
        if text.contains("presence_slide") && text.contains("s1") {
            found = true;
            break;
        }
    }
    assert!(found, "peer B must receive presence_slide");
}

#[tokio::test]
async fn ws_add_object_fanout() {
    let mut deck = ErapDeck::empty();
    deck.tenant_id = "t1".into();
    deck.slides[0].id = "s1".into();
    let state = AppState::new("http://127.0.0.1:1".into(), true, JWT_SECRET.to_vec());
    state.decks.lock().await.insert("deck-o".into(), deck);
    let app = server::router(state);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    let tok_a = token("u-a");
    let tok_b = token("u-b");
    let (mut a, _) = connect_async(format!(
        "ws://{addr}/api/v1/presentations/deck-o/sync?access_token={tok_a}"
    ))
    .await
    .unwrap();
    let (mut b, _) = connect_async(format!(
        "ws://{addr}/api/v1/presentations/deck-o/sync?access_token={tok_b}"
    ))
    .await
    .unwrap();
    drain_hello(&mut a).await;
    drain_hello(&mut b).await;
    let op = serde_json::json!({
        "type": "add_object",
        "slide_id": "s1",
        "object": {
            "id": "o1",
            "kind": "shape_rect",
            "x": 0.2, "y": 0.2, "w": 0.3, "h": 0.2, "z": 0,
            "fill": "#90caf9", "stroke": "#1565c0"
        }
    });
    a.send(Message::Text(op.to_string().into())).await.unwrap();
    let ack = recv_text_skip_hello(&mut a).await;
    assert_eq!(ack, "ack");
    let peer = recv_text_skip_hello(&mut b).await;
    assert!(peer.contains("o1") || peer.contains("add_object") || peer.contains("shape_rect"), "{peer}");
}
