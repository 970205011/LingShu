use std::convert::Infallible;
use std::env;
use std::sync::Arc;
use std::time::Duration;

use async_stream::stream;
use async_trait::async_trait;
use axum::Router;
use axum::extract::{Json, Path, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::{get, post};
use lingshu_types::Platform;
use serde::{Deserialize, Serialize};
use tokio::sync::{Mutex, mpsc, oneshot};
use tracing::{debug, error, info, warn};

use crate::ids::adapter::{
    IncomingMessage, MessageMetadata, OutgoingMessage, PlatformAdapter, PlatformDescriptor,
};

const MAX_MESSAGE_LENGTH: usize = 100_000;
const DEFAULT_PORT: u16 = 8642;
const DEFAULT_HOST: &str = "127.0.0.1";

pub static API_SERVER_DESCRIPTOR: PlatformDescriptor = PlatformDescriptor {
    platform: Platform::Api,
    id: "api_server",
    name: "API Server",
    emoji: "🔌",
    delivery_experience: crate::ids::adapter::DeliveryExperience::ClientControlled,
    attachments: "none",
    routing: "request_id",
    max_chars: MAX_MESSAGE_LENGTH,
    supports_allowlist: false,
    supports_home_channel: false,
};

pub struct ApiServerAdapter {
    host: String,
    port: u16,
    api_key: Option<String>,
    cors_origins: Vec<String>,
}

impl ApiServerAdapter {
    pub fn from_env() -> Option<Self> {
        if !Self::is_available() {
            return None;
        }
        let host = env::var("API_SERVER_HOST").unwrap_or_else(|_| DEFAULT_HOST.to_string());
        let port: u16 = env::var("API_SERVER_PORT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(DEFAULT_PORT);
        let api_key = env::var("API_SERVER_KEY").ok();
        let cors_origins = env::var("API_SERVER_CORS_ORIGINS")
            .unwrap_or_default()
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| s.trim().to_string())
            .collect();

        Some(Self {
            host,
            port,
            api_key,
            cors_origins,
        })
    }

    pub fn is_available() -> bool {
        env::var("API_SERVER_ENABLED")
            .map(|v| v.eq_ignore_ascii_case("true") || v == "1")
            .unwrap_or(false)
    }
}

type ResponseMap = Arc<dashmap::DashMap<String, oneshot::Sender<String>>>;

#[derive(Debug, Clone, Serialize)]
struct StoredResponse {
    id: String,
    object: String,
    created: u64,
    output: String,
}

type ResponseStore = Arc<dashmap::DashMap<String, StoredResponse>>;

#[derive(Clone)]
struct AppState {
    tx: mpsc::Sender<IncomingMessage>,
    response_map: ResponseMap,
    responses: ResponseStore,
    api_key: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ChatRequest {
    messages: Vec<ChatMessage>,
    #[allow(dead_code)]
    model: Option<String>,
    #[allow(dead_code)]
    stream: Option<bool>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct ChatResponse {
    id: String,
    object: String,
    created: u64,
    model: String,
    choices: Vec<ChatChoice>,
    usage: ChatUsage,
}

#[derive(Debug, Serialize)]
struct ChatChoice {
    index: u32,
    message: ChatMessage,
    finish_reason: String,
}

#[derive(Debug, Serialize)]
struct ChatUsage {
    prompt_tokens: u32,
    completion_tokens: u32,
    total_tokens: u32,
}

#[derive(Debug, Serialize)]
struct StreamChunk {
    id: String,
    object: String,
    created: u64,
    model: String,
    choices: Vec<StreamChoice>,
}

#[derive(Debug, Serialize)]
struct StreamChoice {
    index: u32,
    delta: StreamDelta,
    finish_reason: Option<String>,
}

#[derive(Debug, Serialize)]
struct StreamDelta {
    #[serde(skip_serializing_if = "Option::is_none")]
    role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    content: Option<String>,
}

#[derive(Debug, Serialize)]
struct ModelsResponse {
    object: String,
    data: Vec<ModelEntry>,
}

#[derive(Debug, Serialize)]
struct ModelEntry {
    id: String,
    object: String,
    created: u64,
    owned_by: String,
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn check_auth(state: &AppState, headers: &HeaderMap) -> Result<(), StatusCode> {
    if let Some(ref expected) = state.api_key {
        let auth = headers
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        let provided = auth.strip_prefix("Bearer ").unwrap_or(auth);
        use subtle::ConstantTimeEq;
        if !bool::from(provided.as_bytes().ct_eq(expected.as_bytes())) {
            return Err(StatusCode::UNAUTHORIZED);
        }
    }
    Ok(())
}

fn validate_bind_address(host: &str, api_key: &Option<String>) -> anyhow::Result<()> {
    let is_localhost = host == "127.0.0.1" || host == "::1" || host == "localhost";
    if !is_localhost && api_key.is_none() {
        anyhow::bail!(
            "API_SERVER_KEY required when binding to non-localhost address '{}'. \
             Set API_SERVER_KEY env var or bind to 127.0.0.1.",
            host
        );
    }
    Ok(())
}

async fn health() -> impl IntoResponse {
    let body = serde_json::json!({ "status": "ok", "version": env!("CARGO_PKG_VERSION") });
    (
        StatusCode::OK,
        [(
            axum::http::header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        )],
        Json(body),
    )
}

#[derive(Debug, Deserialize)]
struct CreateResponseRequest {
    input: String,
    #[allow(dead_code)]
    model: Option<String>,
}

#[derive(Debug, Serialize)]
struct CreateResponseResponse {
    id: String,
    object: String,
    created: u64,
    status: String,
}

async fn create_response(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateResponseRequest>,
) -> Result<(StatusCode, Json<CreateResponseResponse>), StatusCode> {
    check_auth(&state, &headers)?;

    if req.input.is_empty() || req.input.len() > MAX_MESSAGE_LENGTH {
        return Err(StatusCode::BAD_REQUEST);
    }

    let id = uuid::Uuid::new_v4().to_string();
    let now = unix_now();
    let (resp_tx, resp_rx) = oneshot::channel::<String>();
    state.response_map.insert(id.clone(), resp_tx);

    let incoming = IncomingMessage {
        platform: Platform::Api,
        user_id: "api".to_string(),
        channel_id: Some(id.clone()),
        chat_type: crate::ids::adapter::ChatType::Dm,
        text: req.input,
        thread_id: None,
        metadata: MessageMetadata {
            message_id: Some(id.clone()),
            channel_id: Some(id.clone()),
            thread_id: None,
            user_display_name: Some("API Client".to_string()),
            attachments: Vec::new(),
            ..Default::default()
        },
    };

    if state.tx.send(incoming).await.is_err() {
        error!("API server: message channel closed");
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }

    let store = state.responses.clone();
    let stored_id = id.clone();
    tokio::spawn(async move {
        if let Ok(Ok(text)) = tokio::time::timeout(Duration::from_secs(300), resp_rx).await {
            store.insert(
                stored_id.clone(),
                StoredResponse {
                    id: stored_id,
                    object: "response".into(),
                    created: now,
                    output: text,
                },
            );
        }
    });

    Ok((
        StatusCode::CREATED,
        Json(CreateResponseResponse {
            id,
            object: "response".into(),
            created: now,
            status: "in_progress".into(),
        }),
    ))
}

async fn get_response(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<StoredResponse>, StatusCode> {
    check_auth(&state, &headers)?;
    state
        .responses
        .get(&id)
        .map(|r| Json(r.clone()))
        .ok_or(StatusCode::NOT_FOUND)
}

async fn delete_response(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<StatusCode, StatusCode> {
    check_auth(&state, &headers)?;
    if state.responses.remove(&id).is_some() {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

async fn list_models(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ModelsResponse>, StatusCode> {
    check_auth(&state, &headers)?;

    let now = unix_now();

    Ok(Json(ModelsResponse {
        object: "list".into(),
        data: vec![ModelEntry {
            id: "lingshu".into(),
            object: "model".into(),
            created: now,
            owned_by: "lingshu".into(),
        }],
    }))
}

async fn chat_completions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ChatRequest>,
) -> Result<axum::response::Response, StatusCode> {
    check_auth(&state, &headers)?;

    let user_msg = req
        .messages
        .iter()
        .rev()
        .find(|m| m.role == "user")
        .map(|m| m.content.clone())
        .unwrap_or_default();

    if user_msg.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let streaming = req.stream.unwrap_or(false);
    let request_id = uuid::Uuid::new_v4().to_string();

    if streaming {
        let (resp_tx, resp_rx) = oneshot::channel::<String>();
        state.response_map.insert(request_id.clone(), resp_tx);

        let incoming = IncomingMessage {
            platform: Platform::Api,
            user_id: "api".to_string(),
            channel_id: Some(request_id.clone()),
            chat_type: crate::ids::adapter::ChatType::Dm,
            text: user_msg,
            thread_id: None,
            metadata: MessageMetadata {
                message_id: Some(request_id.clone()),
                channel_id: Some(request_id.clone()),
                thread_id: None,
                user_display_name: Some("API Client".to_string()),
                attachments: Vec::new(),
                ..Default::default()
            },
        };

        if state.tx.send(incoming).await.is_err() {
            error!("API server: message channel closed");
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }

        let rid = request_id.clone();
        let stream = make_sse_stream(rid, resp_rx);
        let sse = Sse::new(stream).keep_alive(KeepAlive::default());
        Ok(sse.into_response())
    } else {
        let (resp_tx, resp_rx) = oneshot::channel::<String>();
        state.response_map.insert(request_id.clone(), resp_tx);

        let incoming = IncomingMessage {
            platform: Platform::Api,
            user_id: "api".to_string(),
            channel_id: Some(request_id.clone()),
            chat_type: crate::ids::adapter::ChatType::Dm,
            text: user_msg,
            thread_id: None,
            metadata: MessageMetadata {
                message_id: Some(request_id.clone()),
                channel_id: Some(request_id.clone()),
                thread_id: None,
                user_display_name: Some("API Client".to_string()),
                attachments: Vec::new(),
                ..Default::default()
            },
        };

        if state.tx.send(incoming).await.is_err() {
            error!("API server: message channel closed");
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }

        let response_text = match tokio::time::timeout(Duration::from_secs(300), resp_rx).await {
            Ok(Ok(text)) => text,
            Ok(Err(_)) => {
                state.response_map.remove(&request_id);
                return Err(StatusCode::INTERNAL_SERVER_ERROR);
            }
            Err(_) => {
                state.response_map.remove(&request_id);
                return Err(StatusCode::GATEWAY_TIMEOUT);
            }
        };

        let now = unix_now();
        let request_id_preview = &request_id[..8];

        let resp = ChatResponse {
            id: format!("chatcmpl-{request_id_preview}"),
            object: "chat.completion".into(),
            created: now,
            model: "lingshu".into(),
            choices: vec![ChatChoice {
                index: 0,
                message: ChatMessage {
                    role: "assistant".into(),
                    content: response_text,
                },
                finish_reason: "stop".into(),
            }],
            usage: ChatUsage {
                prompt_tokens: 0,
                completion_tokens: 0,
                total_tokens: 0,
            },
        };

        Ok(Json(resp).into_response())
    }
}

fn make_sse_stream(
    request_id: String,
    resp_rx: oneshot::Receiver<String>,
) -> impl futures::Stream<Item = Result<Event, Infallible>> {
    stream! {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let chat_id = format!("chatcmpl-{}", &request_id[..8]);

        yield Ok(Event::default().data(serde_json::to_string(&StreamChunk {
            id: chat_id.clone(),
            object: "chat.completion.chunk".into(),
            created: now,
            model: "lingshu".into(),
            choices: vec![StreamChoice {
                index: 0,
                delta: StreamDelta {
                    role: Some("assistant".into()),
                    content: None,
                },
                finish_reason: None,
            }],
        }).unwrap_or_default()));

        match tokio::time::timeout(Duration::from_secs(300), resp_rx).await {
            Ok(Ok(text)) => {
                for chunk in text.split_inclusive(|c: char| c.is_whitespace() || c == '\n') {
                    yield Ok(Event::default().data(serde_json::to_string(&StreamChunk {
                        id: chat_id.clone(),
                        object: "chat.completion.chunk".into(),
                        created: now,
                        model: "lingshu".into(),
                        choices: vec![StreamChoice {
                            index: 0,
                            delta: StreamDelta {
                                role: None,
                                content: Some(chunk.to_string()),
                            },
                            finish_reason: None,
                        }],
                    }).unwrap_or_default()));
                }
            }
            _ => {}
        }

        yield Ok(Event::default().data(serde_json::to_string(&StreamChunk {
            id: chat_id.clone(),
            object: "chat.completion.chunk".into(),
            created: now,
            model: "lingshu".into(),
            choices: vec![StreamChoice {
                index: 0,
                delta: StreamDelta {
                    role: None,
                    content: None,
                },
                finish_reason: Some("stop".into()),
            }],
        }).unwrap_or_default()));

        yield Ok(Event::default().data("[DONE]"));
    }
}

#[async_trait]
impl PlatformAdapter for ApiServerAdapter {
    fn platform(&self) -> Platform {
        Platform::Api
    }

    fn descriptor(&self) -> &'static PlatformDescriptor {
        &API_SERVER_DESCRIPTOR
    }

    fn env_prefix(&self) -> Option<&'static str> {
        None
    }

    fn parse_target(&self, _target: &str) -> Option<crate::ids::adapter::ResolvedTarget> {
        None
    }

    async fn start(&self, tx: mpsc::Sender<IncomingMessage>) -> anyhow::Result<()> {
        validate_bind_address(&self.host, &self.api_key)?;

        info!("API Server adapter starting on {}:{}", self.host, self.port);

        let response_map: ResponseMap = Arc::new(dashmap::DashMap::new());
        let responses: ResponseStore = Arc::new(dashmap::DashMap::new());

        {
            let mut guard = RESPONSE_MAP.lock().await;
            *guard = Some(response_map.clone());
        }

        let state = AppState {
            tx,
            response_map,
            responses,
            api_key: self.api_key.clone(),
        };

        let cors_origins = Arc::new(self.cors_origins.clone());

        let app = Router::new()
            .route("/v1/chat/completions", post(chat_completions))
            .route("/v1/models", get(list_models))
            .route("/v1/responses", post(create_response))
            .route(
                "/v1/responses/{id}",
                get(get_response).delete(delete_response),
            )
            .route("/v1/health", get(health))
            .route("/health", get(health))
            .with_state(state)
            .layer(axum::middleware::from_fn(security_headers_middleware))
            .layer(axum::middleware::from_fn(move |req, next| {
                let origins = cors_origins.clone();
                cors_middleware(req, next, origins)
            }));

        let addr = format!("{}:{}", self.host, self.port);
        let listener = tokio::net::TcpListener::bind(&addr).await?;
        info!(
            "API Server listening on http://{} (OpenAI-compatible)",
            addr
        );
        axum::serve(listener, app).await?;
        Ok(())
    }

    async fn send(&self, msg: OutgoingMessage) -> anyhow::Result<()> {
        let channel_id = msg
            .metadata
            .channel_id
            .as_deref()
            .ok_or_else(|| anyhow::anyhow!("No API request_id"))?;

        let guard = RESPONSE_MAP.lock().await;
        if let Some(ref map) = *guard {
            if let Some((_, tx)) = map.remove(channel_id) {
                let _ = tx.send(msg.text);
                debug!("API response sent for {}", channel_id);
            } else {
                warn!("No pending API request for {}", channel_id);
            }
        }

        Ok(())
    }

    fn format_response(&self, text: &str, _metadata: &MessageMetadata) -> String {
        text.to_string()
    }

    fn max_message_length(&self) -> usize {
        MAX_MESSAGE_LENGTH
    }

    fn supports_markdown(&self) -> bool {
        true
    }

    fn supports_images(&self) -> bool {
        false
    }

    fn supports_files(&self) -> bool {
        false
    }
}

async fn security_headers_middleware(
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(
        HeaderName::from_static("x-content-type-options"),
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        HeaderName::from_static("referrer-policy"),
        HeaderValue::from_static("no-referrer"),
    );
    response
}

async fn cors_middleware(
    request: axum::extract::Request,
    next: axum::middleware::Next,
    allowed_origins: Arc<Vec<String>>,
) -> axum::response::Response {
    let origin = request
        .headers()
        .get(axum::http::header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    let mut response = next.run(request).await;

    let allow_origin: Option<HeaderValue> = if allowed_origins.is_empty() {
        None
    } else if let Some(ref o) = origin {
        if allowed_origins.iter().any(|a| a == o) {
            o.parse().ok()
        } else {
            None
        }
    } else {
        None
    };

    if let Some(origin_value) = allow_origin {
        let headers = response.headers_mut();
        headers.insert(
            axum::http::header::ACCESS_CONTROL_ALLOW_ORIGIN,
            origin_value,
        );
        headers.insert(
            HeaderName::from_static("access-control-allow-methods"),
            HeaderValue::from_static("GET, POST, DELETE, OPTIONS"),
        );
        headers.insert(
            HeaderName::from_static("access-control-allow-headers"),
            HeaderValue::from_static("Content-Type, Authorization, Idempotency-Key"),
        );
        headers.insert(
            HeaderName::from_static("access-control-max-age"),
            HeaderValue::from_static("600"),
        );
    }

    response
}

static RESPONSE_MAP: std::sync::LazyLock<Mutex<Option<ResponseMap>>> =
    std::sync::LazyLock::new(|| Mutex::new(None));

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_max_length() {
        assert_eq!(MAX_MESSAGE_LENGTH, 100_000);
    }

    #[test]
    fn auth_timing_safe_correct_token() {
        let state = AppState {
            tx: mpsc::channel(1).0,
            response_map: Arc::new(dashmap::DashMap::new()),
            responses: Arc::new(dashmap::DashMap::new()),
            api_key: Some("test-key-123".to_string()),
        };
        let mut headers = HeaderMap::new();
        headers.insert("authorization", "Bearer test-key-123".parse().unwrap());
        assert!(check_auth(&state, &headers).is_ok());
    }

    #[test]
    fn auth_wrong_token_rejected() {
        let state = AppState {
            tx: mpsc::channel(1).0,
            response_map: Arc::new(dashmap::DashMap::new()),
            responses: Arc::new(dashmap::DashMap::new()),
            api_key: Some("correct-key".to_string()),
        };
        let mut headers = HeaderMap::new();
        headers.insert("authorization", "Bearer wrong-key".parse().unwrap());
        assert_eq!(check_auth(&state, &headers), Err(StatusCode::UNAUTHORIZED));
    }

    #[test]
    fn auth_missing_header_rejected() {
        let state = AppState {
            tx: mpsc::channel(1).0,
            response_map: Arc::new(dashmap::DashMap::new()),
            responses: Arc::new(dashmap::DashMap::new()),
            api_key: Some("some-key".to_string()),
        };
        let headers = HeaderMap::new();
        assert_eq!(check_auth(&state, &headers), Err(StatusCode::UNAUTHORIZED));
    }

    #[test]
    fn auth_no_key_configured_allows_all() {
        let state = AppState {
            tx: mpsc::channel(1).0,
            response_map: Arc::new(dashmap::DashMap::new()),
            responses: Arc::new(dashmap::DashMap::new()),
            api_key: None,
        };
        let headers = HeaderMap::new();
        assert!(check_auth(&state, &headers).is_ok());
    }

    #[test]
    fn bind_guard_localhost_no_key() {
        assert!(validate_bind_address("127.0.0.1", &None).is_ok());
        assert!(validate_bind_address("::1", &None).is_ok());
        assert!(validate_bind_address("localhost", &None).is_ok());
    }

    #[test]
    fn bind_guard_public_no_key_rejected() {
        assert!(validate_bind_address("0.0.0.0", &None).is_err());
        assert!(validate_bind_address("192.168.1.100", &None).is_err());
    }

    #[test]
    fn bind_guard_public_with_key_ok() {
        let key = Some("my-api-key".to_string());
        assert!(validate_bind_address("0.0.0.0", &key).is_ok());
        assert!(validate_bind_address("192.168.1.100", &key).is_ok());
    }
}

pub struct ApiServerRegistrar;

impl ApiServerRegistrar {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl crate::ids::registrar::PlatformRegistrar for ApiServerRegistrar {
    fn platform_id(&self) -> &str {
        "api_server"
    }

    fn platform_name(&self) -> &str {
        "API Server"
    }

    fn capabilities(&self) -> crate::ids::common::PlatformCapabilities {
        crate::ids::common::PlatformCapabilities {
            platform_type: crate::ids::common::PlatformType::LongPoll,
            supports_real_time: false,
            requires_public_ip: false,
            requires_cli_install: false,
            cli_name: None,
        }
    }

    async fn register(&self) -> anyhow::Result<crate::ids::common::RegistrationResult> {
        anyhow::bail!("API Server registration requires manual configuration. Please provide API server settings via environment variables.")
    }

    fn requires_manual_config(&self) -> bool {
        true
    }
}

impl Default for ApiServerRegistrar {
    fn default() -> Self {
        Self::new()
    }
}