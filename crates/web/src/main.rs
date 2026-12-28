use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use unstuck_core::{build_plan, rooms::ROOMS, state, Support};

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

fn new_task<const N: usize>(index: usize, title: String, extra: [(&str, serde_json::Value); N]) -> state::Task {
    state::Task {
        id: format!("{}-{index}", js_sys::Date::now()),
        title,
        done: false,
        extra: extra.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
    }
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
            for step in plan.steps {
                let estimate = format!("{} min", step.minutes).into();
                d.tasks.push(new_task(d.tasks.len(), step.text, [("estimate", estimate)]));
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

    let dump = RwSignal::new(String::new());
    let save_dump = move |_| {
        let text = dump.get_untracked().trim().to_string();
        let Some(first) = text.lines().next() else { return };
        let title: String = first.chars().take(90).collect();
        // Added at the end, so it does not push aside the current step.
        data.update(|d| d.tasks.push(new_task(d.tasks.len(), title, [("note", text.clone().into())])));
        dump.set(String::new());
    };

    let name = RwSignal::new(String::new());
    let lines = RwSignal::new(String::new());
    let save_routine = move |_| {
        let title = name.get_untracked().trim().to_string();
        let steps: Vec<String> = lines.get_untracked().lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect();
        if title.is_empty() || steps.is_empty() {
            return;
        }
        data.update(|d| d.routines.push(state::Routine {
            id: format!("{}", js_sys::Date::now()),
            name: title,
            extra: [("steps".to_string(), steps.into())].into_iter().collect(),
        }));
        name.set(String::new());
        lines.set(String::new());
    };
    let routines = move || {
        data.with(|d| {
            d.routines
                .iter()
                .map(|r| {
                    let (run_id, delete_id) = (r.id.clone(), r.id.clone());
                    view! {
                        <li>
                            {r.name.clone()}
                            <button on:click=move |_| data.update(|d| {
                                let steps: Vec<String> = d.routines.iter()
                                    .find(|r| r.id == run_id)
                                    .and_then(|r| r.extra.get("steps")?.as_array())
                                    .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                                    .unwrap_or_default();
                                for step in steps {
                                    d.tasks.push(new_task(d.tasks.len(), step, [("estimate", "3 min".into())]));
                                }
                            })>"Add its steps"</button>
                            <button on:click=move |_| if confirm("Delete this routine?") {
                                data.update(|d| d.routines.retain(|r| r.id != delete_id));
                            }>"Delete"</button>
                        </li>
                    }
                })
                .collect_view()
        })
    };

    // Photos stay in memory only and are gone when the app closes.
    let before = RwSignal::new(None::<String>);
    let after = RwSignal::new(None::<String>);
    let room = RwSignal::new(0usize);
    let added = RwSignal::new("");
    let photo = |url: RwSignal<Option<String>>| move |ev: leptos::ev::Event| {
        let Some(input) = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()) else { return };
        let Some(file) = input.files().and_then(|f| f.get(0)) else { return };
        if let Ok(new) = web_sys::Url::create_object_url_with_blob(&file) {
            if let Some(old) = url.get_untracked() {
                let _ = web_sys::Url::revoke_object_url(&old);
            }
            url.set(Some(new));
        }
    };
    let add_room = move |_| {
        let (_, steps) = ROOMS[room.get_untracked()];
        data.update(|d| {
            for step in steps {
                d.tasks.push(new_task(d.tasks.len(), step.to_string(), [("estimate", "5 min".into())]));
            }
        });
        added.set("Added to your steps.");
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
                <summary>"Brain dump"</summary>
                <textarea aria-label="Everything on your mind" prop:value=dump on:input=move |e| dump.set(event_target_value(&e))></textarea>
                <button on:click=save_dump>"Save brain dump"</button>
            </details>
            <details>
                <summary>"Routines"</summary>
                <ul>{routines}</ul>
                <input aria-label="Routine name" placeholder="Routine name" prop:value=name on:input=move |e| name.set(event_target_value(&e))/>
                <textarea aria-label="Routine steps" placeholder="One step per line" prop:value=lines on:input=move |e| lines.set(event_target_value(&e))></textarea>
                <button on:click=save_routine>"Save routine"</button>
            </details>
            <details>
                <summary>"Room reset"</summary>
                <label>"Before photo"<input type="file" accept="image/*" on:change=photo(before)/></label>
                {move || before.get().map(|src| view! { <img src=src alt="Before"/> })}
                <label>"Which room?"
                    <select on:change=move |e| {
                        room.set(event_target_value(&e).parse().unwrap_or(0));
                        added.set("");
                    }>
                        {ROOMS.iter().enumerate().map(|(i, (name, _))| view! { <option value=i.to_string()>{*name}</option> }).collect_view()}
                    </select>
                </label>
                <button on:click=add_room>"Add room steps"</button>
                <p role="status">{move || added.get()}</p>
                <label>"After photo"<input type="file" accept="image/*" on:change=photo(after)/></label>
                {move || after.get().map(|src| view! { <img src=src alt="After"/> })}
                <p>"Photos are not saved or uploaded."</p>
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
