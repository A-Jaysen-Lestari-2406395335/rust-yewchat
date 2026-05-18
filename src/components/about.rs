use yew::prelude::*;
use yew_router::prelude::*;

use crate::Route;

#[function_component(About)]
pub fn about() -> Html {
    html! {
        <div class="min-h-screen bg-slate-50 px-6 py-12 text-slate-900">
            <div class="mx-auto max-w-4xl rounded-3xl bg-white p-8 shadow-sm ring-1 ring-slate-200 md:p-10">
                <p class="text-sm font-semibold uppercase tracking-wide text-slate-500">{"Experiment 3.2"}</p>
                <h1 class="mt-3 text-4xl font-semibold tracking-tight">{"What changed in this version"}</h1>
                <p class="mt-4 max-w-3xl text-base leading-7 text-slate-600">
                    {"The original tutorial already worked, so the focus here was to make the client easier to use and easier to read."}
                </p>

                <div class="mt-8 grid gap-4 md:grid-cols-3">
                    <div class="rounded-2xl border border-slate-200 bg-slate-50 p-5">
                        <h2 class="text-base font-semibold">{"Simpler layout"}</h2>
                        <p class="mt-2 text-sm leading-6 text-slate-600">{"The pages now use a light theme, smaller visual elements, and clearer spacing."}</p>
                    </div>
                    <div class="rounded-2xl border border-slate-200 bg-slate-50 p-5">
                        <h2 class="text-base font-semibold">{"Clearer text"}</h2>
                        <p class="mt-2 text-sm leading-6 text-slate-600">{"Labels and instructions were rewritten so the flow is easier to understand."}</p>
                    </div>
                    <div class="rounded-2xl border border-slate-200 bg-slate-50 p-5">
                        <h2 class="text-base font-semibold">{"Extra page"}</h2>
                        <p class="mt-2 text-sm leading-6 text-slate-600">{"An About page was added to explain the changes made in Experiment 3.2."}</p>
                    </div>
                </div>

                <div class="mt-8 flex flex-wrap gap-3">
                    <Link<Route> to={Route::Login} classes="rounded-2xl bg-slate-900 px-5 py-3 text-sm font-medium text-white">
                        {"Back to Login"}
                    </Link<Route>>
                    <Link<Route> to={Route::Chat} classes="rounded-2xl border border-slate-300 bg-white px-5 py-3 text-sm font-medium text-slate-900">
                        {"Open Chat"}
                    </Link<Route>>
                </div>
            </div>
        </div>
    }
}
