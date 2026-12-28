use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use unstuck_core::{build_plan, state, Support};

// Separate from the beta's key so the two never overwrite each other.
const KEY: &str = "unstuck.rust.state";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

#[wasm_bindgen(module = "/src/db.js")]
extern "C" {
    #[wasm_bindgen(catch)]
    async fn get(key: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn put(key: &str, value: &str) -> Result<JsValue, JsValue>;
}

/// IndexedDB first; localStorage if it is empty (older saves) or unavailable.
async fn load() -> state::State {
    let saved = match get(KEY).await.ok().and_then(|v| v.as_string()) {
        Some(json) => Some(json),
        None => storage().and_then(|s| s.get_item(KEY).ok().flatten()),
    };
    let Some(json) = saved else { return Default::default() };
    match state::import(&json) {
        Ok(data) => data,
        Err(_) => {
            // Keep unreadable data instead of overwriting it.
            let backup = format!("{KEY}.unreadable");
            if put(&backup, &json).await.is_err() {
                if let Some(s) = storage() {
                    let _ = s.set_item(&backup, &json);
                }
            }
            Default::default()
        }
    }
}

fn confirm(message: &str) -> bool {
    web_sys::window().is_some_and(|w| w.confirm_with_message(message).unwrap_or(false))
}

#[component]
fn App() -> impl IntoView {
    let data = RwSignal::new(state::State::default());
    // Nothing is shown or saved until the stored data has been read.
    let loaded = RwSignal::new(false);
    leptos::task::spawn_local(async move {
        data.set(load().await);
        loaded.set(true);
    });
    let title = RwSignal::new(String::new());
    let support = RwSignal::new(String::from("some"));

    Effect::new(move |_| {
        let json = data.with(|d| serde_json::to_string(d));
        let (true, Ok(json)) = (loaded.get(), json) else { return };
        leptos::task::spawn_local(async move {
            if put(KEY, &json).await.is_err() {
                if let Some(s) = storage() {
                    let _ = s.set_item(KEY, &json);
                }
            }
        });
    });

    let add = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let task = title.get_untracked();
        if task.trim().is_empty() {
            return;
        }
        let level = match support.get_untracked().as_str() {
            "lots" => Support::Lots,
            "little" => Support::Little,
            _ => Support::Some,
        };
        let plan = build_plan(&task, level);
        data.update(|d| {
            d.support = support.get_untracked();
            let stamp = js_sys::Date::now();
            for step in plan.steps {
                d.tasks.push(state::Task {
                    id: format!("{stamp}-{}", d.tasks.len()),
                    title: step.text,
                    done: false,
                    extra: [("estimate".to_string(), format!("{} min", step.minutes).into())].into_iter().collect(),
                });
            }
        });
        title.set(String::new());
    };

    let next = move || data.with(|d| d.tasks.iter().position(|t| !t.done).map(|i| (i, d.tasks[i].title.clone())));

    let message = RwSignal::new("");
    let import = move |ev: leptos::ev::Event| {
        let Some(input) = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()) else { return };
        let Some(file) = input.files().and_then(|f| f.get(0)) else { return };
        input.set_value("");
        leptos::task::spawn_local(async move {
            let text = wasm_bindgen_futures::JsFuture::from(file.text()).await.ok().and_then(|v| v.as_string());
            match text.and_then(|t| state::import(&t).ok()) {
                Some(new) if confirm("Replace what is here with this backup?") => {
                    data.set(new);
                    message.set("Backup imported.");
                }
                Some(_) => {}
                None => message.set("That file is not an Unstuck backup. Nothing changed."),
            }
        });
    };

    let steps = move || {
        data.with(|d| {
            d.tasks
                .iter()
                .filter(|t| !t.done)
                .map(|t| {
                    let (edit_id, remove_id) = (t.id.clone(), t.id.clone());
                    view! {
                        <li>
                            <input aria-label="Step" prop:value=t.title.clone() on:change=move |e| {
                                let text = event_target_value(&e);
                                data.update(|d| if let Some(t) = d.tasks.iter_mut().find(|t| t.id == edit_id) {
                                    t.title = text;
                                });
                            }/>
                            <button on:click=move |_| data.update(|d| d.tasks.retain(|t| t.id != remove_id))>"Remove"</button>
                        </li>
                    }
                })
                .collect_view()
        })
    };

    // Seconds left on the timer, and when it ends if running.
    let left = RwSignal::new(0u32);
    let ends = RwSignal::new(None::<f64>);
    let current = Memo::new(move |_| data.with(|d| d.tasks.iter().find(|t| !t.done).map(|t| {
        let minutes = t.extra.get("estimate")
            .and_then(|v| v.as_str())
            .and_then(|s| s.split_whitespace().next()?.parse::<u32>().ok())
            .unwrap_or(5);
        (t.id.clone(), minutes)
    })));
    // A new step gets a fresh, stopped timer.
    Effect::new(move |_| {
        ends.set(None);
        left.set(current.get().map_or(0, |(_, m)| m * 60));
    });
    // Counting from a deadline stays right when a background tab is throttled.
    let tick = move || {
        if let Some(end) = ends.get_untracked() {
            let secs = ((end - js_sys::Date::now()) / 1000.0).ceil().max(0.0) as u32;
            left.set(secs);
            if secs == 0 {
                ends.set(None);
            }
        }
    };
    if let Ok(handle) = set_interval_with_handle(tick, std::time::Duration::from_millis(500)) {
        on_cleanup(move || handle.clear());
    }
    let toggle = move |_| {
        if ends.get_untracked().is_some() {
            tick();
            ends.set(None);
        } else {
            if left.get_untracked() == 0 {
                left.set(current.get_untracked().map_or(0, |(_, m)| m * 60));
            }
            ends.set(Some(js_sys::Date::now() + f64::from(left.get_untracked()) * 1000.0));
        }
    };

    view! {
        <main style:display=move || if loaded.get() { "" } else { "none" }>
            <h1>"Unstuck"</h1>
            <form on:submit=add>
                <label>"What are you stuck on?"
                    <input prop:value=title on:input=move |e| title.set(event_target_value(&e))/>
                </label>
                <label>"How much help?"
                    <select on:change=move |e| support.set(event_target_value(&e))>
                        <option value="some">"Some structure"</option>
                        <option value="lots">"Lots of help"</option>
                        <option value="little">"Just a nudge"</option>
                    </select>
                </label>
                <button>"Break it down"</button>
            </form>
            {move || next().map(|(i, text)| view! {
                <section aria-live="polite">
                    <h2>"Just this step"</h2>
                    <p>{text}</p>
                    <p role="timer">{move || format!("{}:{:02}", left.get() / 60, left.get() % 60)}</p>
                    <button on:click=toggle>{move || if ends.get().is_some() { "Pause" } else { "Start timer" }}</button>
                    <button on:click=move |_| data.update(|d| d.tasks[i].done = true)>"Done"</button>
                </section>
            })}
            <details>
                <summary>"All steps"</summary>
                <ul>{steps}</ul>
            </details>
            <details>
                <summary>"Import a beta backup"</summary>
                <input type="file" accept=".json,application/json" on:change=import/>
                <p role="status">{move || message.get()}</p>
            </details>
        </main>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}
