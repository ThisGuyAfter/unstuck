use leptos::prelude::*;
use unstuck_core::{build_plan, state, Support};

// Separate from the beta's key so the two never overwrite each other.
const KEY: &str = "unstuck.rust.state";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

fn load() -> state::State {
    storage()
        .and_then(|s| s.get_item(KEY).ok()?)
        .and_then(|json| state::import(&json).ok())
        .unwrap_or_default()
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
            for step in plan.steps {
                d.tasks.push(state::Task {
                    id: format!("{}", d.tasks.len()),
                    title: step.text,
                    done: false,
                    extra: Default::default(),
                });
            }
        });
        title.set(String::new());
    };

    let next = move || data.with(|d| d.tasks.iter().position(|t| !t.done).map(|i| (i, d.tasks[i].title.clone())));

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
        </main>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}
