mod components;
mod pages;

use dioxus::prelude::*;

use components::layout::Layout;
use pages::{dashboard::Dashboard, settings::Settings, users::Users};

#[derive(Clone, Routable, Debug, PartialEq)]
enum Route {
    #[layout(Layout)]
    #[route("/")]
    Dashboard {},
    #[route("/users")]
    Users {},
    #[route("/settings")]
    Settings {},
}

fn main() {
    launch(App);
}

#[allow(non_snake_case)]
fn App() -> Element {
    rsx! {
        Router::<Route> {}
    }
}
