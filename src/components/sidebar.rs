use dioxus::prelude::*;
use crate::Route;

#[component]
pub fn Sidebar() -> Element {
    rsx! {
        aside {
            class: "sidebar",
            style: "
                width: 250px;
                background: linear-gradient(180deg, #2c3e50 0%, #34495e 100%);
                color: white;
                display: flex;
                flex-direction: column;
                box-shadow: 2px 0 5px rgba(0,0,0,0.1);
            ",

            div {
                class: "sidebar-header",
                style: "
                    padding: 2rem 1.5rem;
                    border-bottom: 1px solid rgba(255,255,255,0.1);
                ",
                h1 {
                    style: "
                        margin: 0;
                        font-size: 1.5rem;
                        font-weight: 700;
                    ",
                    "Admin Dashboard"
                }
                p {
                    style: "
                        margin: 0.5rem 0 0 0;
                        font-size: 0.875rem;
                        opacity: 0.8;
                    ",
                    "Management Panel"
                }
            }

            nav {
                class: "sidebar-nav",
                style: "
                    flex: 1;
                    padding: 1rem 0;
                ",

                Link {
                    to: Route::Dashboard {},
                    class: "nav-item",
                    style: "
                        display: flex;
                        align-items: center;
                        padding: 0.875rem 1.5rem;
                        color: white;
                        text-decoration: none;
                        transition: all 0.2s;
                        &:hover {{
                            background-color: rgba(255,255,255,0.1);
                            padding-left: 2rem;
                        }}
                    ",
                    span {
                        style: "margin-right: 0.75rem; font-size: 1.25rem;",
                        "📊"
                    }
                    span { "Dashboard" }
                }

                Link {
                    to: Route::Users {},
                    class: "nav-item",
                    style: "
                        display: flex;
                        align-items: center;
                        padding: 0.875rem 1.5rem;
                        color: white;
                        text-decoration: none;
                        transition: all 0.2s;
                        &:hover {{
                            background-color: rgba(255,255,255,0.1);
                            padding-left: 2rem;
                        }}
                    ",
                    span {
                        style: "margin-right: 0.75rem; font-size: 1.25rem;",
                        "👥"
                    }
                    span { "Users" }
                }

                Link {
                    to: Route::Settings {},
                    class: "nav-item",
                    style: "
                        display: flex;
                        align-items: center;
                        padding: 0.875rem 1.5rem;
                        color: white;
                        text-decoration: none;
                        transition: all 0.2s;
                        &:hover {{
                            background-color: rgba(255,255,255,0.1);
                            padding-left: 2rem;
                        }}
                    ",
                    span {
                        style: "margin-right: 0.75rem; font-size: 1.25rem;",
                        "⚙️"
                    }
                    span { "Settings" }
                }
            }

            div {
                class: "sidebar-footer",
                style: "
                    padding: 1.5rem;
                    border-top: 1px solid rgba(255,255,255,0.1);
                ",
                div {
                    style: "
                        display: flex;
                        align-items: center;
                    ",
                    div {
                        style: "
                            width: 40px;
                            height: 40px;
                            border-radius: 50%;
                            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
                            display: flex;
                            align-items: center;
                            justify-content: center;
                            margin-right: 0.75rem;
                        ",
                        span { "👤" }
                    }
                    div {
                        p {
                            style: "margin: 0; font-weight: 600; font-size: 0.875rem;",
                            "Admin User"
                        }
                        p {
                            style: "margin: 0; font-size: 0.75rem; opacity: 0.7;",
                            "admin@example.com"
                        }
                    }
                }
            }
        }
    }
}
