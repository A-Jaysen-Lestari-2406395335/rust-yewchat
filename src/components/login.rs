use web_sys::HtmlInputElement;
use yew::functional::*;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::Route;
use crate::User;

#[function_component(Login)]
pub fn login() -> Html {
    let username = use_state(String::new);
    let user = use_context::<User>().expect("No context found.");
    let history = use_history().expect("history to be available");

    let oninput = {
        let current_username = username.clone();

        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            current_username.set(input.value());
        })
    };

    let onclick = {
        let username = username.clone();
        let user = user.clone();
        let history = history.clone();

        Callback::from(move |_| {
            let trimmed = username.trim().to_string();
            if trimmed.is_empty() {
                return;
            }

            *user.username.borrow_mut() = trimmed;
            history.push(Route::Chat);
        })
    };

    html! {
       <div class="min-h-screen bg-slate-50 text-slate-900">
            <div class="mx-auto flex min-h-screen max-w-5xl items-center px-6 py-12">
                <div class="grid w-full gap-10 lg:grid-cols-[1.2fr_0.9fr]">
                    <section class="self-center">
                        <p class="text-sm font-semibold uppercase tracking-wide text-slate-500">{"Tutorial 3"}</p>
                        <h1 class="mt-3 text-4xl font-semibold tracking-tight text-slate-900 md:text-5xl">
                            {"Simple web chat with Yew and WebSocket"}
                        </h1>
                        <p class="mt-4 max-w-2xl text-base leading-7 text-slate-600">
                            {"Enter a username, connect to the websocket server, and start chatting. This version uses a simpler light layout so the interface is easier to read."}
                        </p>
                        <div class="mt-6 flex flex-wrap gap-3 text-sm text-slate-600">
                            <span class="rounded-full bg-white px-4 py-2 shadow-sm ring-1 ring-slate-200">{"Login page"}</span>
                            <span class="rounded-full bg-white px-4 py-2 shadow-sm ring-1 ring-slate-200">{"Chat page"}</span>
                            <span class="rounded-full bg-white px-4 py-2 shadow-sm ring-1 ring-slate-200">{"About page"}</span>
                        </div>
                    </section>
                    <section class="rounded-3xl bg-white p-8 shadow-sm ring-1 ring-slate-200">
                        <div>
                            <p class="text-sm font-medium text-slate-500">{"Sign in"}</p>
                            <h2 class="mt-2 text-2xl font-semibold text-slate-900">{"Join the chat room"}</h2>
                            <p class="mt-2 text-sm leading-6 text-slate-600">
                                {"Use any username. After that you will be redirected to the chat page."}
                            </p>
                        </div>
                        <div class="mt-6 flex flex-col gap-4">
                            <input
                                {oninput}
                                value={(*username).clone()}
                                class="rounded-2xl border border-slate-300 bg-white px-4 py-3 text-base text-slate-900 outline-none transition focus:border-slate-900"
                                placeholder="Enter username"
                            />
                            <button
                                type="button"
                                {onclick}
                                disabled={username.trim().is_empty()}
                                class="rounded-2xl bg-slate-900 px-5 py-3 text-sm font-medium text-white transition hover:bg-slate-800 disabled:cursor-not-allowed disabled:bg-slate-300"
                            >
                                {"Open Chat"}
                            </button>
                            <Link<Route> to={Route::About} classes="text-sm text-slate-500 underline-offset-4 hover:text-slate-900 hover:underline">
                                {"Read the creative notes"}
                            </Link<Route>>
                        </div>
                    </section>
                </div>
            </div>
        </div>
    }
}
