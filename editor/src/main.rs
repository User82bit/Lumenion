use dioxus::prelude::*;

mod creation;
mod home;
mod projects;
mod settings;

fn main() {
    dioxus::launch(app);
}

fn app() -> Element {
    rsx! {
        document::Stylesheet { href: asset!("/assets/main.css") }
        home::Home {}
    }
}
