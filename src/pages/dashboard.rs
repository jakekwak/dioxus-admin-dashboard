use dioxus::prelude::*;

#[component]
pub fn Dashboard() -> Element {
    rsx! {
        div {
            class: "dashboard",

            h1 {
                style: "
                    font-size: 2rem;
                    margin: 0 0 0.5rem 0;
                    color: #2c3e50;
                ",
                "Dashboard Overview"
            }
            p {
                style: "
                    color: #7f8c8d;
                    margin: 0 0 2rem 0;
                ",
                "Welcome back! Here's what's happening today."
            }

            // Statistics Cards
            div {
                class: "stats-grid",
                style: "
                    display: grid;
                    grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
                    gap: 1.5rem;
                    margin-bottom: 2rem;
                ",

                StatCard {
                    title: "Total Users",
                    value: "2,543",
                    change: "+12.5%",
                    icon: "👥",
                    color: "#667eea"
                }
                StatCard {
                    title: "Revenue",
                    value: "$45,234",
                    change: "+8.2%",
                    icon: "💰",
                    color: "#f093fb"
                }
                StatCard {
                    title: "Active Sessions",
                    value: "1,423",
                    change: "+23.1%",
                    icon: "🔥",
                    color: "#4facfe"
                }
                StatCard {
                    title: "Conversion Rate",
                    value: "3.2%",
                    change: "+0.8%",
                    icon: "📈",
                    color: "#43e97b"
                }
            }

            // Recent Activity Section
            div {
                class: "content-grid",
                style: "
                    display: grid;
                    grid-template-columns: repeat(auto-fit, minmax(400px, 1fr));
                    gap: 1.5rem;
                ",

                div {
                    class: "card",
                    style: "
                        background: white;
                        border-radius: 12px;
                        padding: 1.5rem;
                        box-shadow: 0 2px 8px rgba(0,0,0,0.08);
                    ",

                    h2 {
                        style: "
                            font-size: 1.25rem;
                            margin: 0 0 1rem 0;
                            color: #2c3e50;
                        ",
                        "Recent Activity"
                    }

                    div {
                        style: "display: flex; flex-direction: column; gap: 1rem;",

                        ActivityItem {
                            icon: "👤",
                            text: "New user registered: John Doe",
                            time: "2 minutes ago"
                        }
                        ActivityItem {
                            icon: "💳",
                            text: "Payment received: $299",
                            time: "15 minutes ago"
                        }
                        ActivityItem {
                            icon: "📝",
                            text: "New order placed: #ORD-1234",
                            time: "1 hour ago"
                        }
                        ActivityItem {
                            icon: "⚠️",
                            text: "System maintenance scheduled",
                            time: "3 hours ago"
                        }
                    }
                }

                div {
                    class: "card",
                    style: "
                        background: white;
                        border-radius: 12px;
                        padding: 1.5rem;
                        box-shadow: 0 2px 8px rgba(0,0,0,0.08);
                    ",

                    h2 {
                        style: "
                            font-size: 1.25rem;
                            margin: 0 0 1rem 0;
                            color: #2c3e50;
                        ",
                        "Quick Actions"
                    }

                    div {
                        style: "display: grid; grid-template-columns: repeat(2, 1fr); gap: 0.75rem;",

                        QuickActionButton { icon: "➕", text: "Add User" }
                        QuickActionButton { icon: "📊", text: "View Reports" }
                        QuickActionButton { icon: "📧", text: "Send Email" }
                        QuickActionButton { icon: "🔧", text: "Manage System" }
                    }
                }
            }
        }
    }
}

#[component]
fn StatCard(title: String, value: String, change: String, icon: String, color: String) -> Element {
    rsx! {
        div {
            class: "stat-card",
            style: "
                background: white;
                border-radius: 12px;
                padding: 1.5rem;
                box-shadow: 0 2px 8px rgba(0,0,0,0.08);
                position: relative;
                overflow: hidden;
            ",

            div {
                style: "
                    position: absolute;
                    top: -20px;
                    right: -20px;
                    width: 100px;
                    height: 100px;
                    border-radius: 50%;
                    background: {color};
                    opacity: 0.1;
                ",
            }

            div {
                style: "position: relative; z-index: 1;",

                div {
                    style: "
                        display: flex;
                        justify-content: space-between;
                        align-items: flex-start;
                        margin-bottom: 1rem;
                    ",
                    span {
                        style: "
                            font-size: 2.5rem;
                        ",
                        "{icon}"
                    }
                }

                p {
                    style: "
                        color: #7f8c8d;
                        font-size: 0.875rem;
                        margin: 0 0 0.5rem 0;
                    ",
                    "{title}"
                }

                h3 {
                    style: "
                        font-size: 2rem;
                        margin: 0 0 0.5rem 0;
                        color: #2c3e50;
                    ",
                    "{value}"
                }

                span {
                    style: "
                        display: inline-block;
                        padding: 0.25rem 0.5rem;
                        background: #e8f5e9;
                        color: #43e97b;
                        border-radius: 4px;
                        font-size: 0.875rem;
                        font-weight: 600;
                    ",
                    "{change}"
                }
            }
        }
    }
}

#[component]
fn ActivityItem(icon: String, text: String, time: String) -> Element {
    rsx! {
        div {
            style: "
                display: flex;
                align-items: center;
                padding: 0.75rem;
                background: #f8f9fa;
                border-radius: 8px;
            ",

            span {
                style: "
                    font-size: 1.5rem;
                    margin-right: 1rem;
                ",
                "{icon}"
            }

            div {
                style: "flex: 1;",
                p {
                    style: "
                        margin: 0 0 0.25rem 0;
                        color: #2c3e50;
                        font-size: 0.875rem;
                    ",
                    "{text}"
                }
                p {
                    style: "
                        margin: 0;
                        color: #7f8c8d;
                        font-size: 0.75rem;
                    ",
                    "{time}"
                }
            }
        }
    }
}

#[component]
fn QuickActionButton(icon: String, text: String) -> Element {
    rsx! {
        button {
            style: "
                display: flex;
                flex-direction: column;
                align-items: center;
                justify-content: center;
                padding: 1rem;
                border: 2px solid #e0e0e0;
                background: white;
                border-radius: 8px;
                cursor: pointer;
                transition: all 0.2s;
                &:hover {{
                    border-color: #667eea;
                    background: #f8f9ff;
                }}
            ",

            span {
                style: "font-size: 2rem; margin-bottom: 0.5rem;",
                "{icon}"
            }
            span {
                style: "font-size: 0.875rem; color: #2c3e50; font-weight: 500;",
                "{text}"
            }
        }
    }
}
