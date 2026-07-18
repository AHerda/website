use leptos::prelude::*;

use crate::components::about::About;
use crate::components::footer::Footer;
use crate::components::hero::Hero;
use crate::components::links::Links;
use crate::components::nav::Nav;
use crate::components::projects::Projects;
use crate::components::reading::Reading;
use crate::components::sport::Sport;
use crate::effects::{start_bottom_sentinel_observer, start_section_observer, start_typewriter};

#[component]
pub fn App() -> impl IntoView {
    let (typed, set_typed) = signal(String::new());
    let (active_section, set_active_section) = signal(String::new());

    Effect::new(move |_| {
        start_typewriter(set_typed);
        start_section_observer(set_active_section);
        start_bottom_sentinel_observer(set_active_section);
    });

    view! {
        <Nav active=active_section />
        <Hero typed=typed />
        <About />
        <Projects />
        <Reading />
        <Sport />
        <Links />
        <Footer />
        <div data-sec-end="links" class="scrollspy-sentinel" aria-hidden="true"></div>
    }
}
