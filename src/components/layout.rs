use dioxus::prelude::*;
use crate::components::{sidebar::Sidebar, header::Header};

#[component]
pub fn Layout() -> Element {
    rsx! {
        div {
            class: "admin-layout",
            style: "
                display: flex;
                height: 100vh;
                background-color: #f5f5f5;
            ",

            Sidebar {}

            div {
                class: "main-content",
                style: "
                    flex: 1;
                    display: flex;
                    flex-direction: column;
                    overflow: hidden;
                ",

                Header {}

                main {
                    class: "content-area",
                    style: "
                        flex: 1;
                        overflow-y: auto;
                        padding: 2rem;
                    ",
                    Outlet::<crate::Route> {}
                }
            }
        }
    }
}
