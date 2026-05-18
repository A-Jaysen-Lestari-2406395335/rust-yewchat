use serde::{Deserialize, Serialize};
use web_sys::{HtmlInputElement, KeyboardEvent};
use yew::prelude::*;
use yew_router::prelude::*;

use crate::{services::websocket::WebsocketService, Route, User};

pub enum Msg {
    Connected,
    HandleMsg(String),
    SubmitMessage,
}

#[derive(Deserialize)]
struct MessageData {
    from: String,
    message: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MsgTypes {
    Users,
    Register,
    Message,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WebSocketMessage {
    message_type: MsgTypes,
    data_array: Option<Vec<String>>,
    data: Option<String>,
}

#[derive(Clone)]
struct UserProfile {
    name: String,
    avatar: String,
}

pub struct Chat {
    current_user: String,
    users: Vec<UserProfile>,
    chat_input: NodeRef,
    wss: WebsocketService,
    messages: Vec<MessageData>,
    connected: bool,
}

impl Chat {
    fn send_ws_message(&self, payload: WebSocketMessage) {
        if let Err(e) = self.wss.send(&serde_json::to_string(&payload).unwrap()) {
            log::error!("error sending websocket payload: {:?}", e);
        }
    }
}

impl Component for Chat {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        let (user, _) = ctx
            .link()
            .context::<User>(Callback::noop())
            .expect("context to be set");

        let current_user = user.username.borrow().clone();
        let wss = WebsocketService::new(
            ctx.link().callback(|_| Msg::Connected),
            ctx.link().callback(Msg::HandleMsg),
        );

        Self {
            current_user,
            users: vec![],
            messages: vec![],
            chat_input: NodeRef::default(),
            wss,
            connected: false,
        }
    }

    fn update(&mut self, _ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::Connected => {
                self.connected = true;
                if !self.current_user.trim().is_empty() {
                    self.send_ws_message(WebSocketMessage {
                        message_type: MsgTypes::Register,
                        data: Some(self.current_user.clone()),
                        data_array: None,
                    });
                }
                true
            }
            Msg::HandleMsg(s) => {
                let Ok(msg) = serde_json::from_str::<WebSocketMessage>(&s) else {
                    log::debug!("unable to parse websocket payload: {}", s);
                    return false;
                };

                match msg.message_type {
                    MsgTypes::Users => {
                        let users_from_message = msg.data_array.unwrap_or_default();
                        self.users = users_from_message
                            .iter()
                            .map(|u| UserProfile {
                                name: u.into(),
                                avatar: format!(
                                    "https://avatars.dicebear.com/api/adventurer-neutral/{}.svg",
                                    u
                                ),
                            })
                            .collect();
                        true
                    }
                    MsgTypes::Message => {
                        let Some(data) = msg.data else {
                            return false;
                        };

                        let Ok(message_data) = serde_json::from_str::<MessageData>(&data) else {
                            return false;
                        };

                        self.messages.push(message_data);
                        true
                    }
                    MsgTypes::Register => false,
                }
            }
            Msg::SubmitMessage => {
                let input = self.chat_input.cast::<HtmlInputElement>();
                if let Some(input) = input {
                    let trimmed = input.value().trim().to_string();
                    if trimmed.is_empty() {
                        return false;
                    }

                    self.send_ws_message(WebSocketMessage {
                        message_type: MsgTypes::Message,
                        data: Some(trimmed),
                        data_array: None,
                    });
                    input.set_value("");
                }
                false
            }
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let submit = ctx.link().callback(|_| Msg::SubmitMessage);
        let onkeydown = ctx.link().batch_callback(|event: KeyboardEvent| {
            if event.key() == "Enter" {
                Some(Msg::SubmitMessage)
            } else {
                None
            }
        });

        html! {
            <div class="min-h-screen bg-slate-100 text-slate-900">
                <div class="mx-auto flex min-h-screen max-w-6xl flex-col lg:flex-row">
                    <aside class="w-full border-b border-slate-200 bg-white lg:w-72 lg:border-b-0 lg:border-r">
                        <div class="border-b border-slate-200 px-6 py-5">
                            <div class="flex items-center justify-between">
                                <div>
                                    <h1 class="text-xl font-semibold">{"YewChat"}</h1>
                                    <p class="mt-1 text-sm text-slate-500">{format!("Logged in as {}", self.current_user)}</p>
                                </div>
                                <Link<Route> to={Route::About} classes="text-sm text-slate-500 hover:text-slate-900">
                                    {"About"}
                                </Link<Route>>
                            </div>
                        </div>
                        <div class="px-4 py-4">
                            <p class="px-2 pb-3 text-xs font-semibold uppercase tracking-wide text-slate-500">
                                {format!("Users ({})", self.users.len())}
                            </p>
                            {
                                self.users.iter().map(|u| {
                                    let is_me = u.name == self.current_user;
                                    html! {
                                        <div class="mb-2 flex items-center gap-3 rounded-xl border border-slate-200 bg-slate-50 px-3 py-3">
                                            <img class="h-10 w-10 rounded-full" src={u.avatar.clone()} alt="avatar"/>
                                            <div class="min-w-0">
                                                <div class="truncate text-sm font-medium">{u.name.clone()}</div>
                                                <div class="text-xs text-slate-500">
                                                    {if is_me { "You" } else { "Online" }}
                                                </div>
                                            </div>
                                        </div>
                                    }
                                }).collect::<Html>()
                            }
                        </div>
                    </aside>
                    <main class="flex min-h-[70vh] grow flex-col">
                        <div class="border-b border-slate-200 bg-white px-6 py-5">
                            <h2 class="text-lg font-semibold">{"Chat Room"}</h2>
                            <p class="mt-1 text-sm text-slate-500">
                                {if self.connected {
                                    "Connected to the websocket server."
                                } else {
                                    "Connecting to the websocket server..."
                                }}
                            </p>
                        </div>
                        <div class="grow space-y-4 overflow-auto px-4 py-6 md:px-6">
                            {
                                if self.messages.is_empty() {
                                    html! {
                                        <div class="rounded-2xl border border-dashed border-slate-300 bg-white px-6 py-10 text-center text-slate-500">
                                            {"No messages yet. Send a message to start the conversation."}
                                        </div>
                                    }
                                } else {
                                    self.messages.iter().map(|m| {
                                        let is_me = m.from == self.current_user;
                                        let user = self
                                            .users
                                            .iter()
                                            .find(|u| u.name == m.from)
                                            .cloned()
                                            .unwrap_or(UserProfile {
                                                name: m.from.clone(),
                                                avatar: format!(
                                                    "https://avatars.dicebear.com/api/adventurer-neutral/{}.svg",
                                                    m.from
                                                ),
                                            });

                                        html! {
                                            <div class={classes!("flex", "gap-3", if is_me { Some("justify-end") } else { None })}>
                                                if !is_me {
                                                    <img class="mt-1 h-9 w-9 rounded-full" src={user.avatar.clone()} alt="avatar"/>
                                                }
                                                <div class={classes!(
                                                    "max-w-xl",
                                                    "rounded-2xl",
                                                    "px-4",
                                                    "py-3",
                                                    "shadow-sm",
                                                    if is_me {
                                                        "bg-slate-900 text-white"
                                                    } else {
                                                        "border border-slate-200 bg-white text-slate-900"
                                                    }
                                                )}>
                                                    <div class="mb-1 text-xs font-semibold uppercase tracking-wide opacity-70">
                                                        {m.from.clone()}
                                                    </div>
                                                    <div class="text-sm leading-6">
                                                        {
                                                            if m.message.ends_with(".gif") {
                                                                html! { <img class="rounded-xl" src={m.message.clone()} alt="gif message"/> }
                                                            } else {
                                                                html! { {m.message.clone()} }
                                                            }
                                                        }
                                                    </div>
                                                </div>
                                            </div>
                                        }
                                    }).collect::<Html>()
                                }
                            }
                        </div>
                        <div class="border-t border-slate-200 bg-white px-4 py-4 md:px-6">
                            <div class="flex items-center gap-3 rounded-2xl border border-slate-200 bg-slate-50 p-2">
                                <input
                                    ref={self.chat_input.clone()}
                                    type="text"
                                    placeholder="Write a message"
                                    class="block w-full bg-transparent px-3 py-2 text-sm outline-none"
                                    name="message"
                                    required=true
                                    {onkeydown}
                                />
                                <button onclick={submit} class="rounded-xl bg-slate-900 px-4 py-2 text-sm font-medium text-white">
                                    {"Send"}
                                </button>
                            </div>
                        </div>
                    </main>
                </div>
            </div>
        }
    }
}
