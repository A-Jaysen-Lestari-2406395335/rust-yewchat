#![recursion_limit = "512"]

mod components;
mod services;

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::prelude::*;
use yew::functional::*;
use yew::prelude::*;
use yew_router::prelude::*;

use components::about::About;
use components::chat::Chat;
use components::login::Login;

// When the `wee_alloc` feature is enabled, this uses `wee_alloc` as the global
// allocator.
//
// If you don't want to use `wee_alloc`, you can safely delete this.
#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

#[derive(Debug, Clone, Copy, PartialEq, Routable)]
pub enum Route {
    #[at("/")]
    Login,
    #[at("/chat")]
    Chat,
    #[at("/about")]
    About,
    #[not_found]
    #[at("/404")]
    NotFound,
}

pub type User = Rc<UserInner>;

#[derive(Debug, PartialEq)]
pub struct UserInner {
    pub username: RefCell<String>,
}

#[function_component(Main)]
fn main() -> Html {
    let ctx = use_state(|| {
        Rc::new(UserInner {
            username: RefCell::new("initial".into()),
        })
    });

    html! {
        <ContextProvider<User> context={(*ctx).clone()}>
            <BrowserRouter>
                <div class="flex w-screen h-screen">
                    <Switch<Route> render={Switch::render(switch)}/>
                </div>
            </BrowserRouter>
        </ContextProvider<User>>
    }
}

fn switch(selected_route: &Route) -> Html {
    match selected_route {
        Route::Login => html! {<Login />},
        Route::Chat => html! {<Chat/>},
        Route::About => html! {<About />},
        Route::NotFound => html! {
            <div class="min-h-screen w-full bg-slate-950 text-amber-50 flex items-center justify-center px-6">
                <div class="max-w-xl rounded-[2rem] border border-white/10 bg-white/5 p-10 text-center shadow-2xl backdrop-blur">
                    <p class="text-sm uppercase tracking-[0.4em] text-amber-300">{"404"}</p>
                    <h1 class="mt-4 text-4xl font-black uppercase tracking-tight">{"Signal lost."}</h1>
                    <p class="mt-4 text-base text-slate-200">
                        {"The route you requested is not available in this chat universe."}
                    </p>
                    <div class="mt-8 flex justify-center gap-4">
                        <Link<Route> to={Route::Login} classes="rounded-full bg-amber-300 px-5 py-3 font-bold text-slate-950 transition hover:-translate-y-0.5">
                            {"Back to Login"}
                        </Link<Route>>
                        <Link<Route> to={Route::About} classes="rounded-full border border-white/20 px-5 py-3 font-bold text-white transition hover:bg-white/10">
                            {"Open About"}
                        </Link<Route>>
                    </div>
                </div>
            </div>
        },
    }
}

#[wasm_bindgen]
pub fn run_app() -> Result<(), JsValue> {
    wasm_logger::init(wasm_logger::Config::default());
    yew::start_app::<Main>();
    Ok(())
}
