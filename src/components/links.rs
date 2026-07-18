use leptos::prelude::*;

#[component]
pub fn Links() -> impl IntoView {
    view! {
        <section class="sec sec--bordered links" id="links" data-sec="links">
            <div class="eyebrow">"05 — say hello"</div>
            <h2 class="links__title">"Let's put the kettle on."</h2>
            <p class="links__intro">
                "Open to work and interesting projects. Reach me anywhere below."
            </p>
            <div class="links__row">
                <a class="linkbtn" href="https://example.com">
                    "GitHub " <span class="linkbtn__arrow">"↗"</span>
                </a>
                <a class="linkbtn" href="https://example.com">
                    "LinkedIn " <span class="linkbtn__arrow">"↗"</span>
                </a>
                <a class="linkbtn" href="mailto:you@example.com">
                    "Email " <span class="linkbtn__arrow">"↗"</span>
                </a>
                <a class="linkbtn" href="https://example.com">
                    "CV / Résumé " <span class="linkbtn__arrow">"↗"</span>
                </a>
            </div>
        </section>
    }
}
