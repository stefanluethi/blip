//! The WebSocket source: a connection to an outpost or a target that speaks the blip
//! protocol, natively and in the browser.

use super::source::{Inbox, Source};

#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(not(target_arch = "wasm32"))]
use ewebsock::WsSender as Sender;
#[cfg(target_arch = "wasm32")]
use web::Sender;

/// The name of a connection to `address`: the last part of its path, or its host.
pub fn name_of(address: &str) -> &str {
    let rest = address.split_once("://").map_or(address, |(_, rest)| rest);
    let path = rest.split(['?', '#']).next().unwrap_or(rest);
    path.split('/')
        .rfind(|part| !part.is_empty())
        .unwrap_or("connection")
}

/// A WebSocket connection as a [`Source`]. It is being opened until it tells
/// [`Inbox::opened`].
pub struct WebSocket {
    sender: Sender,
    receiver: ewebsock::WsReceiver,
}

impl WebSocket {
    /// Connects to `address`, e.g. `ws://127.0.0.1:3000/ws/outpost`. `wake_up` is called
    /// from another thread whenever an event arrived, e.g. to repaint.
    pub fn connect(
        address: &str,
        wake_up: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, String> {
        #[cfg(not(target_arch = "wasm32"))]
        let (sender, receiver) =
            ewebsock::connect_with_wakeup(address, ewebsock::Options::default(), wake_up)?;
        #[cfg(target_arch = "wasm32")]
        let (sender, receiver) = web::connect(address, wake_up)?;
        Ok(Self { sender, receiver })
    }
}

impl Source for WebSocket {
    fn poll(&mut self, inbox: &mut Inbox<'_>) {
        while let Some(event) = self.receiver.try_recv() {
            match event {
                ewebsock::WsEvent::Opened => inbox.opened(),
                ewebsock::WsEvent::Message(ewebsock::WsMessage::Binary(frame)) => {
                    inbox.frame(&frame);
                }
                ewebsock::WsEvent::Message(ewebsock::WsMessage::Text(text)) => {
                    log::info!("{text}");
                }
                ewebsock::WsEvent::Message(_) => log::warn!("ws unknown message received"),
                ewebsock::WsEvent::Error(error) => {
                    inbox.failed(error);
                    break;
                }
                ewebsock::WsEvent::Closed => {
                    inbox.closed();
                    break;
                }
            }
        }
    }

    fn send(&mut self, request: &proto::Request) {
        let packet = serde_cbor_2::to_vec(request).expect("requests encode");
        self.sender.send(ewebsock::WsMessage::Binary(packet));
    }

    fn close(&mut self) {
        self.sender.close();
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
