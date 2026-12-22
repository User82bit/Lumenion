use dioxus::prelude::*;

mod home;
mod projects;

fn main() {
    dioxus::launch(app);
}

fn app() -> Element {
    rsx! {
        document::Stylesheet { href: asset!("/assets/main.css") }
        home::Home {}
    }
}
