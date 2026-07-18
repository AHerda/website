use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit};

const PHRASES: [&str; 5] = [
    "careful code.",
    "dark oolong.",
    "fantasy worlds.",
    "good company.",
    "new problems.",
];

/// Types and deletes each phrase in `PHRASES`, cycling forever, mirroring the
/// original recursive `setTimeout` typewriter loop.
pub fn start_typewriter(set_typed: WriteSignal<String>) {
    spawn_local(async move {
        let mut phrase_idx = 0usize;
        let mut cursor: i32 = 0;
        let mut deleting = false;

        loop {
            let word = PHRASES[phrase_idx];
            let word_len = word.chars().count() as i32;

            if !deleting {
                cursor += 1;
                if cursor > word_len {
                    deleting = true;
                    set_typed.set(word.to_string());
                    TimeoutFuture::new(1500).await;
                    continue;
                }
            } else {
                cursor -= 1;
                if cursor < 0 {
                    deleting = false;
                    phrase_idx = (phrase_idx + 1) % PHRASES.len();
                    cursor = 0;
                }
            }

            let visible = cursor.max(0) as usize;
            set_typed.set(word.chars().take(visible).collect());
            TimeoutFuture::new(if deleting { 40 } else { 85 }).await;
        }
    });
}

/// Observes every `[data-sec]` section and updates `set_active` with the id
/// of whichever section is currently crossing the mid-viewport band, so the
/// nav bar can highlight the active link.
pub fn start_section_observer(set_active: WriteSignal<String>) {
    let callback = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
        for entry in entries.iter() {
            let entry: IntersectionObserverEntry = entry.unchecked_into();
            if entry.is_intersecting() {
                if let Some(target) = entry.target().dyn_ref::<Element>() {
                    if let Some(id) = target.get_attribute("data-sec") {
                        set_active.set(id);
                    }
                }
            }
        }
    });

    let options = IntersectionObserverInit::new();
    options.set_root_margin("-45% 0px -50% 0px");

    let Ok(observer) =
        IntersectionObserver::new_with_options(callback.as_ref().unchecked_ref(), &options)
    else {
        return;
    };

    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    if let Ok(sections) = document.query_selector_all("[data-sec]") {
        for i in 0..sections.length() {
            if let Some(node) = sections.item(i) {
                if let Ok(el) = node.dyn_into::<Element>() {
                    observer.observe(&el);
                }
            }
        }
    }

    // Leak the closure so it stays alive for the lifetime of the observer;
    // this is a single-page app whose nav observer runs for the whole session.
    callback.forget();
}

/// Watches the invisible `[data-sec-end]` sentinel placed after the last
/// section. The mid-viewport band `start_section_observer` uses can never
/// reach a short trailing section — there isn't enough page left below it to
/// scroll that band down into it — so once the sentinel at the very bottom
/// of the page becomes visible at all, force its section active regardless
/// of what the band-based observer last reported.
pub fn start_bottom_sentinel_observer(set_active: WriteSignal<String>) {
    let callback = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
        for entry in entries.iter() {
            let entry: IntersectionObserverEntry = entry.unchecked_into();
            if entry.is_intersecting() {
                if let Some(target) = entry.target().dyn_ref::<Element>() {
                    if let Some(id) = target.get_attribute("data-sec-end") {
                        set_active.set(id);
                    }
                }
            }
        }
    });

    let Ok(observer) = IntersectionObserver::new(callback.as_ref().unchecked_ref()) else {
        return;
    };

    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    if let Ok(sentinels) = document.query_selector_all("[data-sec-end]") {
        for i in 0..sentinels.length() {
            if let Some(node) = sentinels.item(i) {
                if let Ok(el) = node.dyn_into::<Element>() {
                    observer.observe(&el);
                }
            }
        }
    }

    callback.forget();
}
