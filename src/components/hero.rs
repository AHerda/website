use leptos::prelude::*;

#[component]
pub fn Hero(typed: ReadSignal<&'static str>) -> impl IntoView {
    view! {
        <header id="top" class="hero">
            <div class="hero__cup">
                <svg class="hero__cup-svg" viewBox="0 0 120 104" aria-hidden="true">
                    <defs>
                        <linearGradient id="cupBody" x1="0" y1="0" x2="0" y2="1">
                            <stop offset="0%" stop-color="#2a2019" />
                            <stop offset="100%" stop-color="#171210" />
                        </linearGradient>
                        <linearGradient id="cupRim" x1="0" y1="0" x2="0" y2="1">
                            <stop offset="0%" stop-color="#3a2a1c" />
                            <stop offset="100%" stop-color="#241811" />
                        </linearGradient>
                        <radialGradient id="liquid" cx="50%" cy="35%" r="75%">
                            <stop offset="0%" stop-color="#5a3a22" />
                            <stop offset="100%" stop-color="#3a2415" />
                        </radialGradient>
                    </defs>

                    <path class="hero__steam-path hero__steam-path--1" d="M40,34 C34,26 46,20 40,12" />
                    <path class="hero__steam-path hero__steam-path--2" d="M60,30 C53,20 67,14 60,4" />
                    <path class="hero__steam-path hero__steam-path--3" d="M80,34 C74,26 86,20 80,12" />

                    <path class="hero__handle" d="M98,56 C118,56 124,64 124,70 C124,76 118,84 98,84" />
                    <path class="hero__cup-body" d="M14,40 L98,40 L92,88 Q90,94 84,94 L28,94 Q22,94 20,88 Z" />
                    <ellipse class="hero__cup-rim" cx="56" cy="40" rx="44" ry="9" />
                    <ellipse class="hero__cup-surface" cx="56" cy="41" rx="35" ry="6" />
                </svg>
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
