use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use unstuck_core::{build_plan, state, Support};

// Separate from the beta's key so the two never overwrite each other.
const KEY: &str = "unstuck.rust.state";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

fn load() -> state::State {
    let Some(store) = storage() else { return Default::default() };
    let Some(json) = store.get_item(KEY).ok().flatten() else { return Default::default() };
    state::import(&json).unwrap_or_else(|_| {
        // Keep unreadable data instead of overwriting it.
        let _ = store.set_item(&format!("{KEY}.unreadable"), &json);
        Default::default()
    })
}

fn confirm(message: &str) -> bool {
    web_sys::window().is_some_and(|w| w.confirm_with_message(message).unwrap_or(false))
}

#[component]
fn App() -> impl IntoView {
    let data = RwSignal::new(load());
    let title = RwSignal::new(String::new());
    let support = RwSignal::new(String::from("some"));

    Effect::new(move |_| {
        let json = data.with(|d| serde_json::to_string(d));
        if let (Some(s), Ok(json)) = (storage(), json) {
            let _ = s.set_item(KEY, &json);
        }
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
                    extra: Default::default(),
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

    view! {
        <main>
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
