use dioxus::prelude::*;

fn main() {
    dioxus::launch(app);
}

fn app() -> Element {
    rsx! {
        document::Stylesheet { href: asset!("/assets/main.css") }
        main {
            h1 { "Lumenion" }
            p { "Native editor — migration preview" }
            p { "Project management and game editing are not yet migrated." }
        }
    }
}
