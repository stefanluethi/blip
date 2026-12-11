//! A fake target that sends a sine, a flag and logs and takes invocations, and the walk
//! an agent does against it through the tools.

use blip_kit::proto::{self, Data, Message};
use blip_kit::store::testing::{FakeTarget, action, frame, hello, record, sample};
use serde_json::{Value, json};
use std::io::ErrorKind;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const TICK: Duration = Duration::from_millis(10);

pub struct Target {
    pub fake: FakeTarget,
    pub invocations: Arc<Mutex<Vec<proto::Invocation>>>,
}

/// A WebSocket server on a free local port, named "sim" by its address.
pub fn fake_target() -> Target {
    let invocations = Arc::<Mutex<Vec<proto::Invocation>>>::default();
    let taken = invocations.clone();
    let fake = FakeTarget::serve("127.0.0.1:0/ws/sim", move |socket| {
        socket.get_ref().set_read_timeout(Some(TICK)).unwrap();
        let _ = simulate(socket, &taken);
    });
    Target { fake, invocations }
}

type Socket = tungstenite::WebSocket<std::net::TcpStream>;

fn simulate(socket: &mut Socket, invocations: &Mutex<Vec<proto::Invocation>>) -> Result<(), ()> {
    let send = |socket: &mut Socket, message: Message| {
        socket
            .send(tungstenite::Message::Binary(frame(&message).into()))
            .map_err(|_| ())
    };
    let speed = proto::Param {
        name: "speed".to_owned(),
        kind: proto::ParamKind::Float {
            min: None,
            max: None,
            step: None,
        },
        unit: String::new(),
        default: None,
    };
    let hello = hello(proto::VERSION, Some("sim"), Some(proto::Clock::Boot));
    send(socket, Message::Hello(hello))?;
    let actions = vec![
        action("set_speed", vec![speed]),
        proto::ActionDescriptor {
            confirm: true,
            ..action("reboot", vec![])
        },
    ];
    send(socket, Message::Actions(actions))?;
    let start = Instant::now();
    let mut tick = 0_u32;
    loop {
        match socket.read() {
            Ok(tungstenite::Message::Binary(bytes)) => {
                if let Ok(proto::Request::Invoke(invocation)) = serde_cbor_2::from_slice(&bytes) {
                    let result = Ok(());
                    send(
                        socket,
                        Message::ActionResult(proto::ActionResult {
                            id: invocation.id,
                            result,
                        }),
                    )?;
                    invocations.lock().unwrap().push(invocation);
                }
            }
            Ok(tungstenite::Message::Close(_)) => return Ok(()),
            Err(tungstenite::Error::Io(error))
                if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(_) => return Err(()),
            Ok(_) => {}
        }
        while TICK * tick <= start.elapsed() {
            let seconds = f64::from(tick) / 100.0;
            let timestamp = u64::from(tick) * TICK.as_nanos() as u64 + 1;
            let sample = |path: &str, value| sample(timestamp, path, value);
            send(
                socket,
                sample("sine", Data::Float((std::f64::consts::TAU * seconds).sin())),
            )?;
            send(
                socket,
                sample("running", Data::Bool((tick / 50).is_multiple_of(2))),
            )?;
            let log = |path: &str, level, message: &str| record(timestamp, path, level, message);
            if tick.is_multiple_of(25) {
                send(socket, log("", proto::level::INFO, "tick"))?;
            }
            if tick.is_multiple_of(100) && tick > 0 {
                send(socket, log("motor", proto::level::WARN, "overheat"))?;
            }
            tick += 1;
        }
    }
}

/// A JSON-RPC request.
pub fn request(id: u64, method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
}

/// The request that opens an MCP session, with the id 1.
pub fn initialize() -> Value {
    let client = json!({"name": "test", "version": "0"});
    let params = json!({"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": client});
    request(1, "initialize", params)
}

/// The result of a tool in `response`: its structured content, or `{"error": text}` if
/// it refused.
pub fn result(response: &Value) -> Value {
    let result = &response["result"];
    if result["isError"] == json!(true) {
        return json!({"error": result["content"][0]["text"]});
    }
    result["structuredContent"].clone()
}

pub fn temp_path(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("blip-mcp-{}-{name}", std::process::id()))
}

/// Waits until the connection is open and starts recording.
pub fn start_recording(call: &mut dyn FnMut(&str, Value) -> Value, target: &Target) {
    let deadline = Instant::now() + Duration::from_secs(5);
    let status = loop {
        let status = call("status", json!({}));
        if status["connections"][0]["open"] == json!(true) {
            break status;
        }
        assert!(
            Instant::now() < deadline,
            "the connection did not open: {status}"
        );
        std::thread::sleep(Duration::from_millis(50));
    };
    assert_eq!(status["recording"], json!(false));
    assert!(target.invocations.lock().unwrap().is_empty());
    assert_eq!(
        call("record", json!({"on": true})),
        json!({"recording": true})
    );
}

/// The steps of the acceptance through `call`, which answers a tool with its result, or
/// `{"error": text}` when the tool refused.
pub fn walk(call: &mut dyn FnMut(&str, Value) -> Value, target: &Target) {
    start_recording(call, target);
    std::thread::sleep(Duration::from_millis(1500));

    let list = call("list", json!({"kind": "traces"}));
    let paths: Vec<_> = list["traces"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["path"].clone())
        .collect();
    assert!(
        paths.contains(&json!("sine")) && paths.contains(&json!("running")),
        "{list}"
    );
    let trace = call("read_trace", json!({"path": "sine", "max_points": 20}));
    assert!(
        (1..=20).contains(&trace["points"].as_array().unwrap().len()),
        "{trace}"
    );

    let invocations = || target.invocations.lock().unwrap().len();
    let set = call(
        "invoke",
        json!({"action": "set_speed", "args": {"speed": 1.5}}),
    );
    assert_eq!(set["outcome"], "accepted", "{set}");
    assert_eq!(invocations(), 1);
    assert!(
        call("invoke", json!({"action": "reboot"}))
            .get("error")
            .is_some()
    );
    assert_eq!(invocations(), 1);

    let wait =
        |condition: Value, timeout_s: f64| json!({"condition": condition, "timeout_s": timeout_s});
    for condition in [
        json!({"crosses": {"path": "sine", "level": 0.5, "edge": "rising"}}),
        json!({"equals": {"path": "running", "state": true}}),
        json!({"log": {"pattern": "overheat"}}),
    ] {
        let hit = call("wait", wait(condition.clone(), 5.0));
        assert_eq!(hit["hit"], json!(true), "{condition}: {hit}");
    }
    for condition in [
        json!({"crosses": {"path": "sine", "level": 5, "edge": "rising"}}),
        json!({"equals": {"path": "running", "state": "nope"}}),
        json!({"log": {"pattern": "never"}}),
    ] {
        let miss = call("wait", wait(condition.clone(), 0.5));
        assert_eq!(miss["hit"], json!(false), "{condition}: {miss}");
    }

    let layout = temp_path("walk.json");
    let args = json!({
        "path": layout.to_str().unwrap(),
        "views": [{"type": "plot", "paths": ["sine"]}, {"type": "logs", "paths": ["motor"]}],
        "arrange": "rows",
    });
    let written = call("write_layout", args);
    let file: Value = serde_json::from_slice(&std::fs::read(&layout).unwrap()).unwrap();
    std::fs::remove_file(&layout).unwrap();
    assert!(
        written["preset"].as_str().unwrap().starts_with("blip-mcp "),
        "{written}"
    );
    assert_eq!(file["presets"][0]["name"], written["preset"]);
    assert_eq!(file["presets"][0]["layout"]["Group"]["kind"], "Vertical");

    let path = temp_path("walk.blip");
    let saved = call(
        "record",
        json!({"on": false, "path": path.to_str().unwrap()}),
    );
    assert!(saved["messages"].as_u64().unwrap() > 0, "{saved}");
    assert!(path.exists());
    std::fs::remove_file(&path).unwrap();
}
