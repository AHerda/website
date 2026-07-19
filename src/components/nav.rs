use leptos::prelude::*;

const LINKS: [(&str, &str); 5] = [
    ("about", "about"),
    ("projects", "projects"),
    ("reading", "reading"),
    ("sport", "sport"),
    ("links", "links"),
];

#[component]
pub fn Nav(active: ReadSignal<String>) -> impl IntoView {
    let items = LINKS
        .into_iter()
        .map(|(id, label)| {
            view! {
                <a
                    class="navlink"
                    class:active=move || active.get() == id
                    href=format!("#{id}")
                >
                    {label}
                </a>
            }
        })
        .collect::<Vec<_>>();

    view! {
        <nav class="nav">
            <a href="#top" class="nav__brand">"Adrian Herda"</a>
            <div class="nav__links">
                {items}
            </div>
        </nav>
    }
}
