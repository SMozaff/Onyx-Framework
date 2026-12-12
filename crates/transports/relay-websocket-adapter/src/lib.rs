//! Real `RelaySocketFactory` backed by `tokio-tungstenite`.
//!
//! `sync-transport` deliberately keeps its public API free of any specific
//! socket library — its own module note says a "`tokio-tungstenite`-backed
//! implementation is expected to be supplied by the composition root". This
//! is that implementation. It replaces `NotYetImplementedSocketFactory`,
//! which returned `TransportError::Unreachable` unconditionally and was the
//! single reason a fully-implemented `CloudRelayTransport` still reported the
//! client as offline.
//!
//! The frames on this socket are `SyncMessage`s in the binary wire format of
//! `sync_transport::message`; this layer neither parses nor interprets them,
//! matching §8.1's boundary ("Chapter 8 only gets them from one replica to
//! another").

use std::{sync::Arc, time::Duration};

use async_trait::async_trait;
use futures_util::{SinkExt, StreamExt};
use sync_transport::{
    cloud_relay::{RelaySocket, RelaySocketFactory},
    PeerInfo, TransportError,
};
use tokio::{
    net::TcpStream,
    sync::{Mutex, RwLock},
    task::JoinHandle,
};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{client::IntoClientRequest, Message},
    MaybeTlsStream, WebSocketStream,
};
use tokio_util::sync::CancellationToken;

/// Percent-encodes a query-string value.
///
/// Hand-rolled rather than pulling in a URL-encoding crate for one call site.
/// The token in practice is a JWT, whose base64url alphabet plus `.` is
/// already URL-safe, so this encodes nothing in the normal case — it exists so
/// that a future non-JWT credential (an opaque token containing `+` or `=`,
/// say) does not silently corrupt itself in transit and produce an
/// authentication failure with no obvious cause.
fn encode_query_value(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Mints a short-lived, single-use relay ticket over a normal authenticated
/// HTTPS call (audit finding H4(b) item 2), rather than putting the real
/// bearer access token in the WebSocket URL.
///
/// Derives the ticket-minting endpoint from `relay_url` (swapping
/// `wss`/`ws` for `https`/`http`, keeping the same host) rather than taking
/// a second configured URL: the relay ticket endpoint always lives on the
/// same host as the relay itself, and a second, independently-configurable
/// URL would be one more place for the two to drift out of sync with no
/// benefit.
async fn mint_relay_ticket(
    relay_url: &str,
    target_id: uuid::Uuid,
    self_replica: uuid::Uuid,
    bearer_token: &str,
) -> Result<String, TransportError> {
    let mut ticket_url = reqwest::Url::parse(relay_url)
        .map_err(|e| TransportError::Platform(format!("invalid relay URL: {e}")))?;
    let host = ticket_url.host_str().unwrap_or_default();
    let is_loopback = host.eq_ignore_ascii_case("localhost")
        || host
            .trim_start_matches('[')
            .trim_end_matches(']')
            .parse::<std::net::IpAddr>()
            .is_ok_and(|address| address.is_loopback());
    if ticket_url.scheme() == "ws" && !is_loopback {
        return Err(TransportError::Platform(
            "insecure relay URL rejected for non-loopback host".to_owned(),
        ));
    }
    if !matches!(ticket_url.scheme(), "ws" | "wss") {
        return Err(TransportError::Platform(
            "relay URL must use ws or wss".to_owned(),
        ));
    }
    let https_scheme = match ticket_url.scheme() {
        "wss" => "https",
        "ws" => "http",
        other => other,
    }
    .to_string();
    ticket_url
        .set_scheme(&https_scheme)
        .map_err(|_| TransportError::Platform("relay URL has an unexpected scheme".to_string()))?;
    // Deliberately NOT under /api/relay -- see routes::relay's own module
    // doc comment: that path prefix is reserved for the dedicated,
    // single-replica relay Deployment's Ingress rule, while minting a
    // ticket is a cheap, stateless, horizontally-scalable operation that
    // belongs on the ordinary, autoscaled API fleet instead.
    ticket_url.set_path("/api/relay-ticket");
    ticket_url.set_query(None);

    let response = reqwest::Client::new()
        .post(ticket_url)
        .bearer_auth(bearer_token)
        .json(&serde_json::json!({
            "target_id": target_id.to_string(),
            "self_replica": self_replica.to_string(),
        }))
        .send()
        .await
        .map_err(|e| TransportError::Platform(format!("relay ticket request failed: {e}")))?;
    if response.status().as_u16() == 501 {
        let route = response
            .json::<serde_json::Value>()
            .await
            .ok()
            .and_then(|body| {
                body.get("route")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_string)
            })
            .unwrap_or_else(|| "/api/relay-ticket".to_string());
        return Err(TransportError::Platform(format!(
            "relay feature unavailable on this API server (501 ROUTE_NOT_MIGRATED: {route})"
        )));
    }
    if !response.status().is_success() {
        return Err(TransportError::Platform(format!(
            "relay ticket request returned {}",
            response.status()
        )));
    }
    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|e| TransportError::Platform(format!("invalid relay ticket response: {e}")))?;
    body["ticket"].as_str().map(str::to_string).ok_or_else(|| {
        TransportError::Platform("relay ticket response missing 'ticket'".to_string())
    })
}

/// Carries this replica's own id because the relay needs it in the handshake:
/// a connection is registered — and therefore addressable — from the moment it
/// opens, not lazily from whatever it happens to send first.
pub struct TungsteniteRelaySocketFactory {
    local_replica: platform_kernel::ReplicaId,
    cancellation_source: Option<Arc<RwLock<CancellationToken>>>,
}

impl TungsteniteRelaySocketFactory {
    pub fn new(local_replica: platform_kernel::ReplicaId) -> Self {
        Self {
            local_replica,
            cancellation_source: None,
        }
    }

    /// Constructs a factory whose active connection attempts are cancelled
    /// when the owning session is logged out or replaced.
    pub fn with_cancellation(
        local_replica: platform_kernel::ReplicaId,
        cancellation_source: Arc<RwLock<CancellationToken>>,
    ) -> Self {
        Self {
            local_replica,
            cancellation_source: Some(cancellation_source),
        }
    }

    async fn connect_inner(
        &self,
        relay_url: &str,
        peer: &PeerInfo,
        bearer_token: &str,
        timeout: Duration,
        cancellation: CancellationToken,
    ) -> Result<Box<dyn RelaySocket>, TransportError> {
        // H4(b): mint a narrow, short-lived, single-use ticket scoped to
        // this specific target replica, rather than sending the real
        // bearer access token as a URL query parameter -- a credential
        // valid for the rest of the API for a full hour, sitting in a URL
        // that can propagate into reverse-proxy/access/diagnostic logs
        // even over WSS. The ticket is still passed as a query parameter
        // (browser WebSocket clients cannot set request headers at all,
        // so a header-only scheme would make the relay unreachable from
        // one of the platforms that has to reach it — see the module's
        // prior note on this), but a leaked ticket is worth dramatically
        // less: it authorizes exactly one connection attempt, to exactly
        // this target, for a handful of seconds.
        let target_id = uuid::Uuid::from_bytes(peer.id.0);
        let self_replica = uuid::Uuid::from_bytes(self.local_replica.0);
        let ticket = tokio::time::timeout(
            timeout,
            mint_relay_ticket(relay_url, target_id, self_replica, bearer_token),
        )
        .await
        .map_err(|_| TransportError::Timeout)??;

        let separator = if relay_url.contains('?') { '&' } else { '?' };
        let url = format!(
            "{relay_url}{separator}ticket={}&self={}",
            encode_query_value(&ticket),
            self_replica
        );

        let request = url
            .as_str()
            .into_client_request()
            .map_err(|e| TransportError::Platform(format!("invalid relay URL: {e}")))?;

        // §8.4 gives every transport a bounded connection-attempt window
        // before the selector falls through to the next one. Without this the
        // fallback chain would stall on a relay that accepts the TCP
        // connection and then never completes the handshake.
        let (stream, _response) = tokio::time::timeout(timeout, connect_async(request))
            .await
            .map_err(|_| TransportError::Timeout)?
            .map_err(|e| match e {
                tokio_tungstenite::tungstenite::Error::Http(response)
                    if response.status().as_u16() == 501 =>
                {
                    TransportError::Platform(
                        "relay WebSocket feature unavailable on this API server (501 ROUTE_NOT_MIGRATED: /api/relay/<target_id>)".to_string()
                    )
                }
                other => TransportError::Platform(format!("relay handshake failed: {other}")),
            })?;

        let stream = Arc::new(Mutex::new(Some(stream)));
        let watcher_stream = Arc::clone(&stream);
        let watcher_cancellation = cancellation.clone();
        let watcher = tokio::spawn(async move {
            watcher_cancellation.cancelled().await;
            if let Some(mut stream) = watcher_stream.lock().await.take() {
                let _ = stream.close(None).await;
            }
        });
        Ok(Box::new(TungsteniteRelaySocket {
            stream,
            watcher: Some(watcher),
            cancellation,
        }))
    }
}

#[async_trait]
impl RelaySocketFactory for TungsteniteRelaySocketFactory {
    async fn connect(
        &self,
        relay_url: &str,
        peer: &PeerInfo,
        bearer_token: &str,
        timeout: Duration,
    ) -> Result<Box<dyn RelaySocket>, TransportError> {
        let cancellation = match self.cancellation_source.as_ref() {
            Some(source) => Some(source.read().await.clone()),
            None => None,
        };

        if let Some(cancellation) = cancellation {
            tokio::select! {
                biased;
                _ = cancellation.cancelled() => Err(TransportError::ConnectionLost),
                result = self.connect_inner(relay_url, peer, bearer_token, timeout, cancellation.clone()) => result,
            }
        } else {
            self.connect_inner(
                relay_url,
                peer,
                bearer_token,
                timeout,
                CancellationToken::new(),
            )
            .await
        }
    }
}

struct TungsteniteRelaySocket {
    /// Shared with the cancellation watcher. This is what makes cancellation
    /// proactive: an idle socket is closed without waiting for a caller to poll
    /// `send_binary`, `recv_binary`, or `close`.
    stream: Arc<Mutex<Option<WebSocketStream<MaybeTlsStream<TcpStream>>>>>,
    watcher: Option<JoinHandle<()>>,
    cancellation: CancellationToken,
}

#[async_trait]
impl RelaySocket for TungsteniteRelaySocket {
    async fn send_binary(&mut self, bytes: Vec<u8>) -> Result<(), TransportError> {
        let mut guard = self.stream.lock().await;
        let stream = guard.as_mut().ok_or(TransportError::ConnectionLost)?;
        let result = tokio::select! {
            biased;
            _ = self.cancellation.cancelled() => Err(TransportError::ConnectionLost),
            result = stream.send(Message::Binary(bytes.into())) => {
                result.map_err(|_| TransportError::ConnectionLost)
            }
        };
        if result.is_err() {
            guard.take();
        }
        result
    }

    async fn recv_binary(&mut self) -> Result<Vec<u8>, TransportError> {
        let mut guard = self.stream.lock().await;
        let stream = guard.as_mut().ok_or(TransportError::ConnectionLost)?;
        loop {
            let next = tokio::select! {
                biased;
                _ = self.cancellation.cancelled() => {
                    guard.take();
                    return Err(TransportError::ConnectionLost);
                }
                next = stream.next() => next,
            };
            match next {
                Some(Ok(Message::Binary(bytes))) => return Ok(bytes.to_vec()),
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => {
                    guard.take();
                    return Err(TransportError::ConnectionLost);
                }
                Some(Ok(_)) => continue,
            }
        }
    }

    async fn close(&mut self) -> Result<(), TransportError> {
        if let Some(watcher) = self.watcher.take() {
            watcher.abort();
        }
        let mut guard = self.stream.lock().await;
        let Some(mut stream) = guard.take() else {
            return Ok(());
        };
        stream
            .close(None)
            .await
            .map_err(|_| TransportError::ConnectionLost)
    }
}

impl Drop for TungsteniteRelaySocket {
    fn drop(&mut self) {
        if let Some(watcher) = self.watcher.take() {
            watcher.abort();
        }
    }
}

#[cfg(test)]
mod cancellation_tests {
    use super::*;
    use axum::{
        extract::{ws::WebSocketUpgrade, State},
        http::{HeaderMap, StatusCode},
        response::IntoResponse,
        routing::{get, post},
        Json, Router,
    };
    use platform_kernel::{OrganizationId, Timestamp};
    use serde_json::{json, Value};
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };
    use tokio::{
        net::TcpListener,
        sync::{Notify, RwLock},
    };
    use tokio_util::sync::CancellationToken;

    fn test_peer() -> PeerInfo {
        PeerInfo {
            id: platform_kernel::ReplicaId::new_random(),
            organization_id: OrganizationId::new_random(),
            endpoints: vec!["127.0.0.1:4433".parse().unwrap()],
            service_name: None,
            mac_address: None,
            bluetooth_address: None,
            last_seen: Timestamp::now(),
            from_cloud: false,
        }
    }

    #[derive(Default)]
    struct MockApi {
        calls: AtomicUsize,
        entered: Notify,
        release: Notify,
        ws_connected: Notify,
        ws_closed: Notify,
        authorization: std::sync::Mutex<Option<String>>,
        body: std::sync::Mutex<Option<String>>,
    }

    async fn ticket_handler(
        State(state): State<Arc<MockApi>>,
        headers: HeaderMap,
        Json(payload): Json<Value>,
    ) -> (StatusCode, Json<Value>) {
        state.calls.fetch_add(1, Ordering::SeqCst);
        *state.authorization.lock().unwrap() = headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        *state.body.lock().unwrap() = Some(payload.to_string());
        state.entered.notify_one();
        state.release.notified().await;
        (
            StatusCode::OK,
            Json(json!({ "ticket": "single-use-test-ticket" })),
        )
    }

    async fn immediate_ticket_handler(
        State(state): State<Arc<MockApi>>,
        headers: HeaderMap,
        Json(payload): Json<Value>,
    ) -> (StatusCode, Json<Value>) {
        state.calls.fetch_add(1, Ordering::SeqCst);
        *state.authorization.lock().unwrap() = headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        *state.body.lock().unwrap() = Some(payload.to_string());
        (
            StatusCode::OK,
            Json(json!({ "ticket": "single-use-test-ticket" })),
        )
    }

    async fn idle_relay_handler(
        State(state): State<Arc<MockApi>>,
        ws: WebSocketUpgrade,
    ) -> impl IntoResponse {
        state.ws_connected.notify_one();
        ws.on_upgrade(move |mut socket| async move {
            while socket.recv().await.is_some() {}
            state.ws_closed.notify_one();
        })
    }

    #[tokio::test]
    async fn rejects_plaintext_remote_relay_without_disclosing_credentials() {
        let factory = TungsteniteRelaySocketFactory::new(platform_kernel::ReplicaId::new_random());
        let result = factory
            .connect(
                "ws://relay.example.invalid",
                &test_peer(),
                "ACCESS_SECRET_DO_NOT_LEAK",
                Duration::from_secs(1),
            )
            .await;

        match result {
            Err(TransportError::Platform(message)) => {
                assert!(!message.contains("ACCESS_SECRET_DO_NOT_LEAK"));
            }
            _ => panic!("plaintext remote relay must be rejected before network I/O"),
        }
    }

    #[tokio::test]
    async fn logout_cancels_an_in_flight_relay_ticket_request_without_url_token_leak() {
        let api = Arc::new(MockApi::default());
        let app = Router::new()
            .route("/api/relay-ticket", post(ticket_handler))
            .with_state(Arc::clone(&api));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let cancellation = Arc::new(RwLock::new(CancellationToken::new()));
        let factory = Arc::new(TungsteniteRelaySocketFactory::with_cancellation(
            platform_kernel::ReplicaId::new_random(),
            Arc::clone(&cancellation),
        ));
        let relay_url = format!("ws://{address}");
        let peer = test_peer();
        let connect_factory = Arc::clone(&factory);
        let connect = tokio::spawn(async move {
            connect_factory
                .connect(
                    &relay_url,
                    &peer,
                    "ACCESS_SECRET_DO_NOT_LEAK",
                    Duration::from_secs(5),
                )
                .await
        });

        api.entered.notified().await;
        cancellation.read().await.cancel();
        let result = connect.await.unwrap();
        assert!(matches!(result, Err(TransportError::ConnectionLost)));
        assert_eq!(api.calls.load(Ordering::SeqCst), 1);
        assert_eq!(
            api.authorization.lock().unwrap().as_deref(),
            Some("Bearer ACCESS_SECRET_DO_NOT_LEAK")
        );
        let body = api.body.lock().unwrap().clone().unwrap();
        assert!(!body.contains("ACCESS_SECRET_DO_NOT_LEAK"));
        api.release.notify_one();
    }

    #[tokio::test]
    async fn cancellation_closes_an_established_idle_relay_socket() {
        let api = Arc::new(MockApi::default());
        let app = Router::new()
            .route("/api/relay-ticket", post(immediate_ticket_handler))
            .route("/api/relay/:target", get(idle_relay_handler))
            .with_state(Arc::clone(&api));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let cancellation = Arc::new(RwLock::new(CancellationToken::new()));
        let factory = TungsteniteRelaySocketFactory::with_cancellation(
            platform_kernel::ReplicaId::new_random(),
            Arc::clone(&cancellation),
        );
        let peer = test_peer();
        let mut socket = factory
            .connect(
                &format!(
                    "ws://{address}/api/relay/{}",
                    uuid::Uuid::from_bytes(peer.id.0)
                ),
                &peer,
                "ACCESS_SECRET_DO_NOT_LEAK",
                Duration::from_secs(2),
            )
            .await
            .unwrap();
        api.ws_connected.notified().await;

        // Do not poll `socket` here. The server observes the close frame only
        // if the cancellation watcher tears down the idle client socket.
        cancellation.read().await.cancel();
        tokio::time::timeout(Duration::from_secs(2), api.ws_closed.notified())
            .await
            .expect("idle relay websocket was not closed after cancellation");
        assert!(matches!(
            socket.send_binary(vec![1, 2, 3]).await,
            Err(TransportError::ConnectionLost)
        ));
    }

    #[tokio::test]
    async fn cancellation_interrupts_a_relay_receive_waiting_for_data() {
        let api = Arc::new(MockApi::default());
        let app = Router::new()
            .route("/api/relay-ticket", post(immediate_ticket_handler))
            .route("/api/relay/:target", get(idle_relay_handler))
            .with_state(Arc::clone(&api));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let cancellation = Arc::new(RwLock::new(CancellationToken::new()));
        let factory = TungsteniteRelaySocketFactory::with_cancellation(
            platform_kernel::ReplicaId::new_random(),
            Arc::clone(&cancellation),
        );
        let peer = test_peer();
        let socket = factory
            .connect(
                &format!(
                    "ws://{address}/api/relay/{}",
                    uuid::Uuid::from_bytes(peer.id.0)
                ),
                &peer,
                "ACCESS_SECRET_DO_NOT_LEAK",
                Duration::from_secs(2),
            )
            .await
            .unwrap();
        api.ws_connected.notified().await;

        let mut receive = tokio::spawn(async move {
            let mut socket = socket;
            socket.recv_binary().await
        });
        assert!(
            tokio::time::timeout(Duration::from_millis(50), &mut receive)
                .await
                .is_err(),
            "receive should remain blocked until data or cancellation"
        );

        cancellation.read().await.cancel();
        let result = tokio::time::timeout(Duration::from_secs(2), receive)
            .await
            .expect("cancellation must interrupt the blocked receive")
            .unwrap();
        assert!(matches!(result, Err(TransportError::ConnectionLost)));
        tokio::time::timeout(Duration::from_secs(2), api.ws_closed.notified())
            .await
            .expect("the cancelled receive must release the socket");
    }
}
