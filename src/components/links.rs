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
                <a class="linkbtn" href="https://github.com/AHerda">
                    "GitHub " <span class="linkbtn__arrow">"↗"</span>
                </a>
                <a class="linkbtn" href="https://linkedin.com/in/adrian-herda-29b9393b4">
                    "LinkedIn " <span class="linkbtn__arrow">"↗"</span>
                </a>
                <a class="linkbtn" href="mailto:adrianherda@gmail.com">
                    "Email " <span class="linkbtn__arrow">"↗"</span>
                </a>
                <a class="linkbtn" href="https://github.com/AHerda/CV/blob/master/dist/resume.pdf">
                    "CV / Résumé " <span class="linkbtn__arrow">"↗"</span>
                </a>
            </div>
        </section>
    }
}
