use leptos::prelude::*;

const SPINES: [(&str, &str, &str); 5] = [
    ("The Dying Earth · Vance", "spine--1", "spine--accent"),
    ("Lyonesse · Vance", "spine--2", "spine--neutral"),
    ("The Gunslinger · King", "spine--3", "spine--accent"),
    ("It · King", "spine--4", "spine--neutral"),
    ("Cugel · Vance", "spine--5", "spine--neutral"),
];

#[component]
pub fn Reading() -> impl IntoView {
    let spines = SPINES
        .into_iter()
        .map(|(title, size_class, tone_class)| {
            let class = format!("spine {size_class} {tone_class}");
            view! {
                <div class=class>
                    <span class="spine__label">{title}</span>
                </div>
            }
        })
        .collect::<Vec<_>>();

    view! {
        <section class="sec sec--bordered" id="reading" data-sec="reading">
            <div class="eyebrow">"03 — on the shelf"</div>
            <p class="reading__intro">
                "Big on fantasy — the wry, strange worlds of Jack Vance and the long shadows of Stephen King. Hover a spine."
            </p>
            <div class="reading__shelf">
                {spines}
            </div>
        </section>
    }
}
