use leptos::prelude::*;

#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer class="site-footer">
            "powered by Tea and Rust · Adrian Herda"
        </footer>
    }
}
