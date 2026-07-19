use leptos::prelude::*;

#[component]
pub fn Sport() -> impl IntoView {
    view! {
        <section class="sec sec--bordered" id="sport" data-sec="sport">
            <div class="eyebrow">"04 — away from the desk"</div>
            <div class="sport__grid">
                <div class="tile">
                    <span class="tile__icon-glyph material-symbols-outlined">"sports_basketball"</span>
                    <h3 class="tile__title">"Basketball"</h3>
                    <p class="tile__desc">
                        "Pickup games and the rhythm of a good passing team. Court time is how I clear my head."
                    </p>
                </div>
                <div class="tile">
                    <span class="tile__icon-glyph material-symbols-outlined">"kitesurfing"</span>
                    <h3 class="tile__title">"Kitesurfing"</h3>
                    <p class="tile__desc">
                        "Wind, water, and a fast learning curve. The closest thing I've found to debugging in real time."
                    </p>
                </div>
            </div>
        </section>
    }
}
