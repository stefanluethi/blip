//! blip-mcp: an MCP server for agents to read the data of a tracing session, wait for
//! conditions in it and drive its targets. It speaks MCP on stdin and stdout, so nothing
//! else may write to stdout; the log goes to stderr. With `--http` it serves HTTP instead.

use blip_kit::mcp::Server;
use blip_kit::store::session::Session;
use blip_kit::store::websocket::{WebSocket, name_of};
use std::net::SocketAddr;
use std::process::ExitCode;
use std::time::{Duration, Instant};

const USAGE: &str = "Usage: blip-mcp [--connect <url>]... [--http <addr>] [--help]

Serves MCP on stdin and stdout until stdin ends, or over HTTP with --http.

  --connect <url>  connect to a target or outpost at start, e.g. ws://127.0.0.1:3000/ws/outpost
  --http <addr>    serve HTTP on the address of one interface, e.g. 127.0.0.1:8765, to
                   clients that send the token in BLIP_MCP_TOKEN as `Authorization: Bearer`
  --help           print this text";

/// What the command line asks for.
struct Options {
    urls: Vec<String>,
    http: Option<SocketAddr>,
}

/// The options, or `None` to print the help.
fn options(args: impl Iterator<Item = String>) -> Result<Option<Options>, String> {
    let mut options = Options {
        urls: vec![],
        http: None,
    };
    let mut args = args;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" => return Ok(None),
            "--connect" => options
                .urls
                .push(args.next().ok_or("--connect needs a url")?),
            "--http" => {
                let addr = args.next().ok_or("--http needs an address")?;
                options.http = Some(addr.parse().map_err(|_| format!("bad address {addr}"))?);
            }
            _ => return Err(format!("unknown option {arg}")),
        }
    }
    Ok(Some(options))
}

fn main() -> ExitCode {
    let Options { urls, http } = match options(std::env::args().skip(1)) {
        Ok(Some(options)) => options,
        Ok(None) => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Err(problem) => {
            eprintln!("blip-mcp: {problem}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    let mut server = Server::new("blip-mcp", env!("CARGO_PKG_VERSION"));
    match http {
        None => server.serve_stdio(),
        Some(addr) => {
            let token = std::env::var("BLIP_MCP_TOKEN").unwrap_or_default();
            if token.is_empty() {
                eprintln!("blip-mcp: --http needs the token of the clients in BLIP_MCP_TOKEN");
                return ExitCode::from(2);
            }
            match server.serve_http(addr, &token) {
                Ok(bound) => eprintln!("blip-mcp serves MCP at http://{bound}/mcp"),
                Err(error) => {
                    eprintln!("blip-mcp: cannot serve HTTP on {addr}: {error}");
                    return ExitCode::from(2);
                }
            }
        }
    }
    let mut session = Session::default();
    for url in urls {
        match WebSocket::connect(&url, server.wake_up()) {
            Ok(socket) => {
                let id = session.add_source(name_of(&url), socket);
                session.set_label(id, &url);
            }
            Err(problem) => {
                eprintln!("blip-mcp: cannot connect to {url}: {problem}");
                return ExitCode::from(2);
            }
        }
    }
    let start = Instant::now();
    while server.is_open() {
        let now = start.elapsed().as_secs_f64();
        session.update(now);
        for (level, text) in session.take_notices() {
            log::warn!("{level:?}: {text}");
        }
        server.poll(&mut session, now);
        server.wait(Duration::from_secs(1));
    }
    ExitCode::SUCCESS
}
