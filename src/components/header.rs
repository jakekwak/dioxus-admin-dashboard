use dioxus::prelude::*;

#[component]
pub fn Header() -> Element {
    let mut search_input = use_signal(|| String::new());

    rsx! {
        header {
            class: "header",
            style: "
                background: white;
                padding: 1rem 2rem;
                border-bottom: 1px solid #e0e0e0;
                display: flex;
                justify-content: space-between;
                align-items: center;
                box-shadow: 0 2px 4px rgba(0,0,0,0.05);
            ",

            div {
                class: "search-bar",
                style: "flex: 1; max-width: 500px;",
                input {
                    r#type: "text",
                    placeholder: "Search...",
                    value: "{search_input}",
                    oninput: move |e| search_input.set(e.value()),
                    style: "
                        width: 100%;
                        padding: 0.625rem 1rem;
                        border: 1px solid #e0e0e0;
                        border-radius: 8px;
                        font-size: 0.875rem;
                        outline: none;
                        transition: all 0.2s;
                        &:focus {{
                            border-color: #667eea;
                            box-shadow: 0 0 0 3px rgba(102, 126, 234, 0.1);
                        }}
                    ",
                }
            }

            div {
                class: "header-actions",
                style: "
                    display: flex;
                    align-items: center;
                    gap: 1rem;
                ",

                button {
                    class: "icon-button",
                    style: "
                        width: 40px;
                        height: 40px;
                        border: none;
                        background: #f5f5f5;
                        border-radius: 50%;
                        cursor: pointer;
                        display: flex;
                        align-items: center;
                        justify-content: center;
                        transition: all 0.2s;
                        font-size: 1.25rem;
                        &:hover {{
                            background: #e0e0e0;
                        }}
                    ",
                    "🔔"
                    span {
                        style: "
                            position: absolute;
                            top: -4px;
                            right: -4px;
                            width: 18px;
                            height: 18px;
                            background: #f44336;
                            border-radius: 50%;
                            font-size: 0.625rem;
                            color: white;
                            display: flex;
                            align-items: center;
                            justify-content: center;
                        ",
                        "3"
                    }
                }

                button {
                    class: "icon-button",
                    style: "
                        width: 40px;
                        height: 40px;
                        border: none;
                        background: #f5f5f5;
                        border-radius: 50%;
                        cursor: pointer;
                        display: flex;
                        align-items: center;
                        justify-content: center;
                        transition: all 0.2s;
                        font-size: 1.25rem;
                        &:hover {{
                            background: #e0e0e0;
                        }}
                    ",
                    "⚙️"
                }
            }
        }
    }
}
