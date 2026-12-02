//! The MCP server: agents read the data of a session and drive it through a fixed set of
//! tools. The application polls it with its session, so the session is used from one
//! thread only; rmcp runs on one thread of its own and forwards each call.

mod handler;
mod layout;
mod read;
mod tools;

use crate::store::session::Session;
use crate::store::{Ingest, Store};
use handler::Handler;
use rmcp::model::{CallToolResult, ContentBlock, Implementation};
use serde_json::{Map, Value};
use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, mpsc};
use std::thread::JoinHandle;
use std::time::Duration;
use tokio::runtime::{Builder, Handle};
use tokio::sync::oneshot;
use tools::{Reply, Waiting};

/// What the handler tells the loop.
enum Message {
    Call(Call),
    /// Data arrived or something else the loop should look at.
    Wake,
    /// A transport ended.
    Closed,
}

/// A call of a tool, to answer on `reply`.
struct Call {
    tool: String,
    args: Map<String, Value>,
    reply: oneshot::Sender<CallToolResult>,
}

/// A call that waits for something: it answers when `waiting` is over or at `deadline`.
struct Pending {
    reply: oneshot::Sender<CallToolResult>,
    waiting: Waiting,
    deadline: f64,
}

/// The MCP server of an application. Serve a transport, then call [`Server::poll`] with
/// the session in the loop of the application, and [`Server::wait`] for the next call
/// when it has nothing else to do.
pub struct Server {
    handler: Handler,
    messages: mpsc::Receiver<Message>,
    /// A message [`Server::wait`] took, for the next [`Server::poll`].
    received: Option<Message>,
    /// The calls that wait for something, none of which blocks another.
    pending: Vec<Pending>,
    /// The time of the last [`Server::poll`], in seconds of the clock of the application.
    now: f64,
    runtime: Handle,
    /// Dropped to stop the runtime.
    stop: Option<oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
    /// The transports still open.
    open: usize,
}

impl Server {
    /// Starts the thread of the async runtime for a server that calls itself `name` and
    /// `version` towards its clients. It serves nothing yet.
    pub fn new(name: &str, version: &str) -> Self {
        let (calls, messages) = mpsc::channel();
        let (stop, stopped) = oneshot::channel::<()>();
        let (handle_sender, handle_receiver) = mpsc::channel();
        let thread = std::thread::spawn(move || {
            let runtime = Builder::new_current_thread()
                .enable_io()
                .enable_time()
                .build()
                .expect("a tokio runtime");
            let _ = handle_sender.send(runtime.handle().clone());
            let _ = runtime.block_on(stopped);
            // a read of stdin cannot be cancelled: do not wait for it
            runtime.shutdown_background();
        });
        Self {
            handler: Handler {
                calls,
                tools: Arc::new(tools::list()),
                info: Implementation::new(name, version),
            },
            messages,
            received: None,
            pending: vec![],
            now: 0.0,
            runtime: handle_receiver.recv().expect("the handle of the runtime"),
            stop: Some(stop),
            thread: Some(thread),
            open: 0,
        }
    }

    /// Serves MCP on stdin and stdout until stdin ends. Nothing else may write to stdout.
    pub fn serve_stdio(&mut self) {
        handler::serve_stdio(&self.runtime, self.handler.clone());
        self.open += 1;
    }

    /// Serves MCP over HTTP on `addr` until the server is dropped, to requests that carry
    /// `token` as bearer token. Returns the address bound, for port 0. Refuses an empty
    /// token and an address of all interfaces, before it binds anything.
    pub fn serve_http(&mut self, addr: SocketAddr, token: &str) -> io::Result<SocketAddr> {
        let refuse = |text| Err(io::Error::new(io::ErrorKind::InvalidInput, text));
        if token.is_empty() {
            return refuse("the token is empty");
        }
        if addr.ip().is_unspecified() {
            return refuse(
                "binding to all interfaces is refused: give the address of one interface",
            );
        }
        let listener = std::net::TcpListener::bind(addr)?;
        listener.set_nonblocking(true)?;
        let bound = listener.local_addr()?;
        handler::serve_http(&self.runtime, self.handler.clone(), listener, bound, token);
        self.open += 1;
        Ok(bound)
    }

    /// A function for the sources the application connects itself: it wakes
    /// [`Server::wait`], so a loop that waits sees data as it arrives.
    pub fn wake_up(&self) -> impl Fn() + Send + Sync + 'static {
        let calls = self.handler.calls.clone();
        move || {
            let _ = calls.send(Message::Wake);
        }
    }

    /// Answers the calls that arrived and those that waited and are done, on `session` at
    /// the time `now` in seconds of the clock of the application, the same every call;
    /// deadlines are in that clock.
    pub fn poll<S: Ingest + Store + Default>(&mut self, session: &mut Session<S>, now: f64) {
        self.now = now;
        for message in self
            .received
            .take()
            .into_iter()
            .chain(self.messages.try_iter())
        {
            match message {
                Message::Call(call) => {
                    let run = tools::run(session, now, &call.tool, call.args, self.wake_up());
                    match run {
                        Ok(Reply::Later(waiting, deadline)) => self.pending.push(Pending {
                            reply: call.reply,
                            waiting,
                            deadline,
                        }),
                        Ok(Reply::Now(value)) => reply(call.reply, Ok(value)),
                        Err(text) => reply(call.reply, Err(text)),
                    }
                }
                Message::Wake => {}
                Message::Closed => self.open -= 1,
            }
        }
        for mut pending in std::mem::take(&mut self.pending) {
            if pending.reply.is_closed() {
                if let Waiting::Connect { id, .. } = pending.waiting {
                    session.remove_source(id);
                }
            } else if let Some(result) =
                tools::check(&mut pending.waiting, session, now, pending.deadline)
            {
                reply(pending.reply, result);
            } else {
                self.pending.push(pending);
            }
        }
        session.send_invocations();
    }

    /// Blocks until a call or a wake-up arrives, or `timeout` or the nearest deadline of
    /// a call that waits passes.
    pub fn wait(&mut self, timeout: Duration) {
        let nearest = (self.pending.iter())
            .map(|pending| pending.deadline - self.now)
            .fold(timeout.as_secs_f64(), f64::min);
        if self.received.is_none() {
            self.received = (self.messages)
                .recv_timeout(Duration::from_secs_f64(nearest.max(0.0)))
                .ok();
        }
    }

    /// Whether a transport is still open, e.g. stdin has not ended.
    pub fn is_open(&self) -> bool {
        self.open > 0
    }
}

/// Answers a call with its `result`.
fn reply(to: oneshot::Sender<CallToolResult>, result: Result<Value, String>) {
    let _ = to.send(match result {
        Ok(value) => CallToolResult::structured(value),
        Err(text) => CallToolResult::error(vec![ContentBlock::text(text)]),
    });
}

impl Drop for Server {
    fn drop(&mut self) {
        drop(self.stop.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests;
