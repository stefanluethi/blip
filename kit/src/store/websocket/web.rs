//! The connection on the web. The one of ewebsock makes the browser hand over what
//! arrives as blobs from the first message it sends on: each is read on its own, so that
//! messages may come out of order, and leaks.

use std::rc::Rc;

use ewebsock::{WsEvent, WsMessage, WsReceiver};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Event, MessageEvent};

pub(super) struct Sender {
    socket: web_sys::WebSocket,
    /// What the socket calls, until it is closed.
    _callbacks: [Closure<dyn Fn(Event)>; 4],
}

/// Connects to `address`, calling `wake_up` with each event.
pub(super) fn connect(
    address: &str,
    wake_up: impl Fn() + Send + Sync + 'static,
) -> Result<(Sender, WsReceiver), String> {
    let socket = web_sys::WebSocket::new(address).map_err(message)?;
    socket.set_binary_type(web_sys::BinaryType::Arraybuffer);
    let (receiver, on_event) = WsReceiver::new_with_callback(wake_up);
    let on_event = Rc::new(on_event);
    let callback = |event_of: fn(Event) -> WsEvent| {
        let on_event = Rc::clone(&on_event);
        Closure::<dyn Fn(Event)>::new(move |event| _ = on_event(event_of(event)))
    };
    let callbacks = [
        callback(|_| WsEvent::Opened),
        callback(received),
        // a browser does not tell what failed
        callback(|_| WsEvent::Error("the connection failed".to_owned())),
        callback(|_| WsEvent::Closed),
    ];
    let [opened, received, failed, closed] =
        (callbacks.each_ref()).map(|callback| Some(callback.as_ref().unchecked_ref()));
    socket.set_onopen(opened);
    socket.set_onmessage(received);
    socket.set_onerror(failed);
    socket.set_onclose(closed);
    let sender = Sender {
        socket,
        _callbacks: callbacks,
    };
    Ok((sender, receiver))
}

/// The message an event of the socket brings.
fn received(event: Event) -> WsEvent {
    let data = event.unchecked_into::<MessageEvent>().data();
    WsEvent::Message(match data.dyn_ref::<js_sys::ArrayBuffer>() {
        Some(buffer) => WsMessage::Binary(js_sys::Uint8Array::new(buffer).to_vec()),
        None => WsMessage::Text(data.as_string().unwrap_or_default()),
    })
}

/// What went wrong, as the browser says.
fn message(error: JsValue) -> String {
    error.unchecked_into::<js_sys::Error>().message().into()
}

impl Sender {
    pub(super) fn send(&mut self, packet: WsMessage) {
        if let WsMessage::Binary(packet) = packet
            && let Err(error) = self.socket.send_with_u8_array(&packet)
        {
            log::error!("Failed to send: {}", message(error));
        }
    }

    pub(super) fn close(&mut self) {
        self.socket.set_onopen(None);
        self.socket.set_onmessage(None);
        self.socket.set_onerror(None);
        self.socket.set_onclose(None);
        self.socket.close().ok();
    }
}

impl Drop for Sender {
    fn drop(&mut self) {
        self.close();
    }
}
