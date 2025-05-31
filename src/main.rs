use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    // Reproduction instructions:
    // Edit string to end with a diffrent opacity (e.g.: bg-pink-700/90)
    let x = "bg-pink-700/30";
    rsx! {
        document::Link { rel: "stylesheet", href: asset!("/assets/tailwind.css") }
        p {
            class: "{x}",
            "Hello there!"
        }
    }
}
