//! The built binary over HTTP: who is let in, and that nothing listens unless asked.

mod common;

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, ChildStderr, Command, Stdio};
use std::time::Duration;

fn command() -> Command {
    // read at run time: see stdio.rs
    Command::new(std::env::var("CARGO_BIN_EXE_blip-mcp").unwrap())
}

/// A blip-mcp that serves HTTP, killed when dropped.
struct Served {
    child: Child,
    port: u16,
    _stderr: BufReader<ChildStderr>,
}

impl Served {
    fn start(url: &str) -> Self {
        let mut child = command()
            .args(["--connect", url, "--http", "127.0.0.1:0"])
            .env("BLIP_MCP_TOKEN", "secret")
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stderr = BufReader::new(child.stderr.take().unwrap());
        let mut line = String::new();
        stderr.read_line(&mut line).unwrap();
        let port = line
            .trim()
            .rsplit(':')
            .next()
            .unwrap()
            .trim_end_matches("/mcp");
        assert!(
            line.starts_with("blip-mcp serves MCP at http://127.0.0.1:"),
            "{line}"
        );
        Self {
            child,
            port: port.parse().unwrap(),
            _stderr: stderr,
        }
    }

    /// POSTs `body` to /mcp with `Host` and the `extra` headers: the status and the body.
    fn post(&self, host: &str, extra: &[(&str, &str)], body: &Value) -> (u16, String) {
        let body = body.to_string();
        let mut request = format!(
            "POST /mcp HTTP/1.1\r\nHost: {host}\r\nContent-Type: application/json\r\n\
             Accept: application/json, text/event-stream\r\nConnection: close\r\n\
             MCP-Protocol-Version: 2025-11-25\r\nContent-Length: {}\r\n",
            body.len()
        );
        for (name, value) in extra {
            request += &format!("{name}: {value}\r\n");
        }
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(30)))
            .unwrap();
        write!(stream, "{request}\r\n{body}").unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        let (head, body) = answer.split_once("\r\n\r\n").expect("an HTTP answer");
        let status = head.split(' ').nth(1).unwrap().parse().unwrap();
        (status, body.to_owned())
    }

    /// The JSON-RPC message with an id in the `data:` line of an answer.
    fn message(body: &str) -> Value {
        (body.lines())
            .filter_map(|line| serde_json::from_str::<Value>(line.strip_prefix("data:")?).ok())
            .find(|message| message.get("id").is_some())
            .unwrap_or_else(|| panic!("no message in {body}"))
    }

    /// Calls `tool` with `args` as the request `id`: its result, see `common::result`.
    fn call(&self, id: u64, tool: &str, args: Value) -> Value {
        let host = format!("127.0.0.1:{}", self.port);
        let auth = [("Authorization", "Bearer secret")];
        let params = json!({"name": tool, "arguments": args});
        let (code, body) = self.post(&host, &auth, &common::request(id, "tools/call", params));
        assert_eq!(code, 200, "{body}");
        common::result(&Self::message(&body))
    }
}

impl Drop for Served {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn http_needs_the_token_its_origin_and_host() {
    // verifies REQ_LIB_MCP_HTTP_TRUST, REQ_LIB_MCP_TRANSPORTS, REQ_MCP_HTTP
    let target = common::fake_target();
    let served = Served::start(&target.fake.url);
    let host = format!("127.0.0.1:{}", served.port);
    let evil = "http://evil.example";
    for (host, extra, status) in [
        (host.as_str(), vec![], 401),
        (&host, vec![("Authorization", "Bearer wrong")], 401),
        (&host, vec![("Authorization", "Bearer secrets")], 401),
        (
            &host,
            vec![("Authorization", "Bearer secret"), ("Origin", evil)],
            403,
        ),
        (
            "evil.example",
            vec![("Authorization", "Bearer secret")],
            403,
        ),
        (&host, vec![("Authorization", "Bearer secret")], 200),
    ] {
        let (code, body) = served.post(host, &extra, &common::initialize());
        assert_eq!(code, status, "{host} {extra:?}: {body}");
        match status {
            401 => assert!(body.is_empty(), "{body}"),
            200 => assert!(Served::message(&body)["result"].is_object(), "{body}"),
            _ => {}
        }
    }
    let mut id = 1;
    common::walk(
        &mut |tool, args| {
            id += 1;
            served.call(id, tool, args)
        },
        &target,
    );
}

#[test]
fn blip_mcp_starts_http_only_when_asked() {
    // verifies REQ_MCP_HTTP
    let target = common::fake_target();
    let port = Served::start(&target.fake.url).port;
    let mut stdio = command()
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
    stdio.kill().unwrap();
    stdio.wait().unwrap();

    for (token, addr, words) in [
        (None, "127.0.0.1:0", "BLIP_MCP_TOKEN"),
        (Some(""), "127.0.0.1:0", "BLIP_MCP_TOKEN"),
        (Some("t"), "0.0.0.0:0", "all interfaces"),
        (Some("t"), "[::]:0", "all interfaces"),
    ] {
        let mut run = command();
        run.args(["--http", addr]).env_remove("BLIP_MCP_TOKEN");
        if let Some(token) = token {
            run.env("BLIP_MCP_TOKEN", token);
        }
        let output = run.stdin(Stdio::null()).output().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{token:?} {addr}: {stderr}");
        assert!(stderr.contains(words), "{token:?} {addr}: {stderr}");
    }
}
