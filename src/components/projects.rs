use leptos::prelude::*;

const PROJECTS: [(&str, &str, &str, &str); 3] = [
    (
        "Cryptography",
        "Rust",
        "A collection of cryptographic primitives and tools — finite fields, elliptic curves, Diffie–Hellman key exchange and Schnorr signatures. Built to be efficient and secure.",
        "https://github.com/AHerda/Cryptography",
    ),
    (
        "Radio Traffic Analyzer",
        "C++",
        "My engineering thesis — a tool for capturing and analyzing radio traffic, developed in C++.",
        "https://github.com/AHerda/sdr-analyzer",
    ),
    (
        "Compiler",
        "C++",
        "A simple compiler supporting variable declarations, arithmetic, and control structures — a study in turning syntax into behaviour.",
        "https://github.com/AHerda/Kompilator",
    ),
];

#[component]
pub fn Projects() -> impl IntoView {
    let cards = PROJECTS
        .into_iter()
        .map(|(title, tag, desc, href)| {
            view! {
                <a class="proj" href=href>
                    <div class="proj__head">
                        <h3 class="proj__title">{title}</h3>
                        <span class="proj__meta">
                            <span class="proj__tag">{tag}</span>
                            <span class="proj-arrow">"↗"</span>
                        </span>
                    </div>
                    <p class="proj__desc">{desc}</p>
                </a>
            }
        })
        .collect::<Vec<_>>();

    view! {
        <section class="sec sec--bordered" id="projects" data-sec="projects">
            <div class="eyebrow">"02 — selected work"</div>
            <div class="projects__list">
                {cards}
            </div>
        </section>
    }
}
