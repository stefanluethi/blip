//! The rmcp side: a handler that forwards each call to the application's loop and waits
//! for the answer, so the session is only ever touched by [`super::Server::poll`].

use super::Message;
use http_body_util::{BodyExt, Empty};
use hyper::body::Bytes;
use hyper::server::conn::http1;
use hyper::service::{Service, service_fn};
use hyper::{Response, StatusCode, header::AUTHORIZATION};
use hyper_util::rt::TokioIo;
use hyper_util::service::TowerToHyperService;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, Implementation, ListToolsResult,
    PaginatedRequestParams, ProgressNotificationParam, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::RequestContext;
use rmcp::transport::stdio_pipes;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt};
use std::net::SocketAddr;
use std::sync::{Arc, mpsc};
use std::time::Duration;
use tokio::runtime::Handle;
use tokio::sync::oneshot;
use tokio::time::{Instant, interval_at};

/// How often a call that takes long tells its client that it still runs.
const PROGRESS: Duration = Duration::from_secs(10);

#[derive(Clone)]
pub(super) struct Handler {
    pub(super) calls: mpsc::Sender<Message>,
    pub(super) tools: Arc<Vec<Tool>>,
    pub(super) info: Implementation,
}

impl ServerHandler for Handler {
    fn get_info(&self) -> ServerConfig {
        let mut config = ServerConfig::default();
        config.capabilities = ServerCapabilities::builder().enable_tools().build();
        config.server_info = self.info.clone();
        config
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items((*self.tools).clone()))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let (reply, mut answer) = oneshot::channel();
        let call = super::Call {
            tool: request.name.into_owned(),
            args: request.arguments.unwrap_or_default(),
            reply,
        };
        self.calls
            .send(Message::Call(call))
            .map_err(|_| ErrorData::internal_error("The server is closed.", None))?;
        let token = context.meta.get_progress_token();
        let mut tick = interval_at(Instant::now() + PROGRESS, PROGRESS);
        let mut count = 0.0;
        loop {
            tokio::select! {
                result = &mut answer => {
                    return result
                        .map(CallToolResponse::Complete)
                        .map_err(|_| ErrorData::internal_error("The call was dropped.", None));
                }
                () = context.ct.cancelled() => {
                    return Err(ErrorData::internal_error("The call was cancelled.", None));
                }
                _ = tick.tick() => if let Some(token) = &token {
                    count += 1.0;
                    let _ = context
                        .peer
                        .notify_progress(ProgressNotificationParam::new(token.clone(), count))
                        .await;
                },
            }
        }
    }
}

/// Serves `handler` on stdin and stdout until stdin ends, then tells the loop.
pub(super) fn serve_stdio(runtime: &Handle, handler: Handler) {
    runtime.spawn(async move {
        let calls = handler.calls.clone();
        if let Ok(running) = handler.serve(stdio_pipes()).await {
            let _ = running.waiting().await;
        }
        let _ = calls.send(Message::Closed);
    });
}

/// Compares in time that depends on the lengths only, not on where the bytes differ.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |diff, (a, b)| diff | (a ^ b)) == 0
}

/// Serves `handler` over HTTP on `listener`, to requests that carry `token` as bearer
/// token; rmcp refuses a foreign `Origin` or `Host`. Every request stands alone.
pub(super) fn serve_http(
    runtime: &Handle,
    handler: Handler,
    listener: std::net::TcpListener,
    bound: SocketAddr,
    token: &str,
) {
    let mut config = StreamableHttpServerConfig::default()
        .with_allowed_origins([format!("http://{bound}")])
        .enforce_origin_validation()
        .with_legacy_session_mode(false);
    if !bound.ip().is_loopback() {
        config = config.with_allowed_hosts([bound.ip().to_string()]);
    }
    let service = StreamableHttpService::new(
        move || Ok(handler.clone()),
        Arc::new(LocalSessionManager::default()),
        config,
    );
    let expected = format!("Bearer {token}");
    runtime.spawn(async move {
        let Ok(listener) = tokio::net::TcpListener::from_std(listener) else {
            return;
        };
        loop {
            let stream = match listener.accept().await {
                Ok((stream, _)) => stream,
                Err(error) => {
                    // e.g. out of file descriptors: wait for some to free up, go on
                    log::warn!("blip-mcp cannot accept a connection: {error}");
                    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                    continue;
                }
            };
            let service = TowerToHyperService::new(service.clone());
            let expected = expected.clone();
            tokio::spawn(async move {
                let guarded = service_fn(|request| {
                    let given = request.headers().get(AUTHORIZATION);
                    let allowed =
                        given.is_some_and(|given| same(given.as_bytes(), expected.as_bytes()));
                    let service = &service;
                    async move {
                        if allowed {
                            service.call(request).await
                        } else {
                            let mut response = Response::new(Empty::<Bytes>::new().boxed());
                            *response.status_mut() = StatusCode::UNAUTHORIZED;
                            Ok(response)
                        }
                    }
                });
                let _ = http1::Builder::new()
                    .serve_connection(TokioIo::new(stream), guarded)
                    .await;
            });
        }
    });
}
