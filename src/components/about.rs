use leptos::prelude::*;

const FACTS: [(&str, &str); 5] = [
    ("fav tea", "Da Hong Pao"),
    ("reading", "Vance · King"),
    ("sport", "hoops · kite"),
    ("langs", "Rust · C++"),
    ("open to", "work · projects"),
];

#[component]
pub fn About() -> impl IntoView {
    let facts = FACTS
        .into_iter()
        .map(|(label, value)| {
            view! {
                <div class="about__fact">
                    <span class="about__fact-label">{label}</span>
                    <span class="about__fact-value">{value}</span>
                </div>
            }
        })
        .collect::<Vec<_>>();

    view! {
        <section class="sec" id="about" data-sec="about">
            <div class="eyebrow">"01 — about me"</div>
            <div class="about__grid">
                <div class="about__text">
                    <p>
                        "I'm a programmer drawn to the parts of the craft that reward patience — cryptography, compilers, systems that have to be exactly right. I work mostly in Rust and C++, and I care as much about how a thing reads as whether it runs."
                    </p>
                    <p>
                        "Away from the editor I'm brewing a pot of Da Hong Pao, lost in Jack Vance or Stephen King, on a basketball court, or chasing wind on a kite. I like slow mornings, sharp problems, and meeting people who have both."
                    </p>
                </div>
                <div class="about__facts">
                    {facts}
                </div>
            </div>
        </section>
    }
}
