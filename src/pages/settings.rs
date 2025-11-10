use dioxus::prelude::*;

#[component]
pub fn Settings() -> Element {
    let mut site_name = use_signal(|| "My Admin Dashboard".to_string());

    rsx! {
        div {
            class: "settings-page",

            h1 { style: "font-size: 2rem; margin: 0 0 0.5rem 0; color: #2c3e50;", "Settings" }
            p { style: "color: #7f8c8d; margin: 0 0 2rem 0;", "Manage your application settings and preferences" }

            div {
                style: "display: grid; gap: 1.5rem;",

                div {
                    class: "card",
                    style: "background: white; border-radius: 12px; padding: 1.5rem; box-shadow: 0 2px 8px rgba(0,0,0,0.08);",

                    h2 {
                        style: "font-size: 1.25rem; margin: 0 0 1.5rem 0; color: #2c3e50; padding-bottom: 1rem; border-bottom: 2px solid #f0f0f0;",
                        "General Settings"
                    }

                    div {
                        style: "display: flex; flex-direction: column; gap: 1.25rem;",
                        div {
                            style: "display: flex; flex-direction: column;",
                            label { style: "font-weight: 600; color: #2c3e50; margin-bottom: 0.5rem; font-size: 0.875rem;", "Site Name" }
                            input {
                                r#type: "text",
                                value: "{site_name}",
                                oninput: move |e| site_name.set(e.value()),
                                style: "padding: 0.75rem; border: 1px solid #e0e0e0; border-radius: 8px; font-size: 0.875rem;",
                            }
                        }
                    }
                }

                div {
                    style: "display: flex; justify-content: flex-end; gap: 1rem;",
                    button {
                        style: "padding: 0.875rem 2rem; background: #e0e0e0; color: #2c3e50; border: none; border-radius: 8px; font-weight: 600; cursor: pointer;",
                        "Cancel"
                    }
                    button {
                        style: "padding: 0.875rem 2rem; background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); color: white; border: none; border-radius: 8px; font-weight: 600; cursor: pointer;",
                        "Save Changes"
                    }
                }
            }
        }
    }
}
