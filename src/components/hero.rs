use leptos::prelude::*;

#[component]
pub fn Hero(typed: ReadSignal<&'static str>) -> impl IntoView {
    view! {
        <header id="top" class="hero">
            <div class="hero__cup">
                <div class="hero__steam hero__steam--1"></div>
                <div class="hero__steam hero__steam--2"></div>
                <div class="hero__steam hero__steam--3"></div>
                <div class="hero__cup-body"></div>
                <div class="hero__cup-rim"></div>
                <div class="hero__cup-surface"></div>
                <div class="hero__handle"></div>
            </div>
            <div class="hero__kicker">"Da Hong Pao · steeping"</div>
            <h1 class="hero__name">"Adrian Herda"</h1>
            <p class="hero__tagline">
                "Programmer. I write careful code, drink dark oolong, and read too much fantasy."
            </p>
            <div class="hero__typed-row">
                "I'm here for "
                <span class="hero__typed">{move || typed.get()}</span>
                <span class="hero__cursor"></span>
            </div>
            <a href="#about" class="hero__scroll">"↓"</a>
        </header>
    }
}
