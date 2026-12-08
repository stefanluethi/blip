//! The built binary on stdio, as an agent runs it.

mod common;

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

struct Client {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<Value>,
    next_id: u64,
    progress: Vec<Value>,
}

impl Client {
    /// Starts blip-mcp with `args` and initializes the session.
    fn start(args: &[&str]) -> Self {
        // read at run time: the shell of the rustc wrapper drops the name with a hyphen
        // at compile time
        let mut child = Command::new(std::env::var("CARGO_BIN_EXE_blip-mcp").unwrap())
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let stdin = child.stdin.take();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let (sender, lines) = channel();
        std::thread::spawn(move || {
            for line in stdout.lines().map_while(Result::ok) {
                let message: Value = serde_json::from_str(&line).expect("stdout is JSON-RPC only");
                assert_eq!(message["jsonrpc"], "2.0", "{line}");
                if sender.send(message).is_err() {
                    break;
                }
            }
        });
        let mut client = Self {
            child,
            stdin,
            lines,
            next_id: 0,
            progress: vec![],
        };
        let init = json!({
            "protocolVersion": "2025-11-25",
            "capabilities": {},
            "clientInfo": {"name": "test", "version": "0"},
        });
        let id = client.send("initialize", init);
        assert!(client.response()["id"] == json!(id));
        client.write(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        client
    }

    fn write(&mut self, message: &Value) {
        let stdin = self.stdin.as_mut().unwrap();
        writeln!(stdin, "{message}").unwrap();
        stdin.flush().unwrap();
    }

    /// Sends a request and returns its id.
    fn send(&mut self, method: &str, params: Value) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.write(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        id
    }

    /// The next response; progress notifications before it are kept.
    fn response(&mut self) -> Value {
        loop {
            let message = self
                .lines
                .recv_timeout(Duration::from_secs(30))
                .expect("an answer");
            if message.get("id").is_some() {
                return message;
            }
            if message["method"] == "notifications/progress" {
                self.progress.push(message);
            }
        }
    }

    /// The result of a tool: its structured content, or `{"error": text}` if it refused.
    fn result(response: &Value) -> Value {
        let result = &response["result"];
        if result["isError"] == json!(true) {
            return json!({"error": result["content"][0]["text"]});
        }
        result["structuredContent"].clone()
    }

    fn call(&mut self, tool: &str, args: Value) -> Value {
        let id = self.send("tools/call", json!({"name": tool, "arguments": args}));
        let response = self.response();
        assert_eq!(response["id"], json!(id), "{response}");
        Self::result(&response)
    }

    /// Closes stdin and waits for the exit of the server.
    fn finish(mut self) -> ExitStatus {
        drop(self.stdin.take());
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status;
            }
            assert!(Instant::now() < deadline, "the server did not exit");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

#[test]
fn blip_mcp_walks_the_acceptance_over_stdio() {
    let target = common::fake_target();
    let mut client = Client::start(&["--connect", &target.url]);
    common::walk(&mut |tool, args| client.call(tool, args), &target);
    assert!(client.finish().success());
}

#[test]
fn pending_waits_answer_other_calls_and_send_progress() {
    let target = common::fake_target();
    let mut client = Client::start(&["--connect", &target.url]);
    common::start_recording(&mut |tool, args| client.call(tool, args), &target);
    let mut tokens = vec![];
    for i in 0..3 {
        let token = format!("wait-{i}");
        let args = json!({
            "name": "wait",
            "arguments": {
                "condition": {"log": {"pattern": "never"}},
                "timeout_s": 10.5,
            },
            "_meta": {"progressToken": token},
        });
        client.send("tools/call", args);
        tokens.push(token);
    }
    let status = client.send("tools/call", json!({"name": "status", "arguments": {}}));
    let first = client.response();
    assert_eq!(first["id"], json!(status), "{first}");
    for _ in 0..3 {
        let miss = Client::result(&client.response());
        assert_eq!(miss["hit"], json!(false), "{miss}");
    }
    for token in tokens {
        let count = client
            .progress
            .iter()
            .filter(|p| p["params"]["progressToken"] == json!(token));
        assert!(count.count() >= 1, "no progress for {token}");
    }
    assert!(client.finish().success());
}

#[test]
fn without_connect_nothing_happens() {
    let target = common::fake_target();
    let mut client = Client::start(&[]);
    let status = client.call("status", json!({}));
    assert_eq!(
        (&status["connections"], &status["recording"]),
        (&json!([]), &json!(false))
    );
    assert_eq!(target.clients.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert!(client.finish().success());
}

#[test]
fn help_names_no_memory_limit() {
    let bin = std::env::var("CARGO_BIN_EXE_blip-mcp").unwrap();
    let output = Command::new(bin).arg("--help").output().unwrap();
    let help = String::from_utf8(output.stdout).unwrap();
    assert!(help.contains("Usage"), "{help}");
    let help = help.to_lowercase();
    assert!(
        !help.contains("memory") && !help.contains("limit"),
        "{help}"
    );
}
