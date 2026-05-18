use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use web_sys::{window, ErrorEvent, Event, MessageEvent, WebSocket};
use yew::Callback;

pub struct WebsocketService {
    socket: WebSocket,
    _onopen: Closure<dyn FnMut(Event)>,
    _onmessage: Closure<dyn FnMut(MessageEvent)>,
    _onerror: Closure<dyn FnMut(ErrorEvent)>,
}

impl WebsocketService {
    pub fn new(on_open: Callback<()>, on_message: Callback<String>) -> Self {
        let host = window()
            .and_then(|w| w.location().hostname().ok())
            .filter(|h| !h.is_empty())
            .unwrap_or_else(|| "127.0.0.1".to_string());
        let ws_url = format!("ws://{}:8080", host);

        let socket = WebSocket::new(&ws_url).expect("websocket to open");

        let open_cb = {
            let on_open = on_open.clone();
            Closure::<dyn FnMut(Event)>::wrap(Box::new(move |_| {
                log::debug!("websocket opened");
                on_open.emit(());
            }))
        };
        socket.set_onopen(Some(open_cb.as_ref().unchecked_ref()));

        let message_cb = {
            let on_message = on_message.clone();
            Closure::<dyn FnMut(MessageEvent)>::wrap(Box::new(move |event: MessageEvent| {
                if let Some(text) = event.data().as_string() {
                    log::debug!("from websocket: {}", text);
                    on_message.emit(text);
                }
            }))
        };
        socket.set_onmessage(Some(message_cb.as_ref().unchecked_ref()));

        let error_cb =
            Closure::<dyn FnMut(ErrorEvent)>::wrap(Box::new(move |event: ErrorEvent| {
                log::error!("websocket error: {:?}", event.message());
            }));
        socket.set_onerror(Some(error_cb.as_ref().unchecked_ref()));

        Self {
            socket,
            _onopen: open_cb,
            _onmessage: message_cb,
            _onerror: error_cb,
        }
    }

    pub fn send(&self, payload: &str) -> Result<(), JsValue> {
        self.socket.send_with_str(payload)
    }
}
