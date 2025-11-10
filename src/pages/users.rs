use dioxus::prelude::*;

#[derive(Clone, Debug, PartialEq)]
struct User {
    id: u32,
    name: String,
    email: String,
    role: String,
    status: String,
}

#[component]
pub fn Users() -> Element {
    let users = use_signal(|| vec![
        User {
            id: 1,
            name: "John Doe".to_string(),
            email: "john@example.com".to_string(),
            role: "Admin".to_string(),
            status: "Active".to_string(),
        },
        User {
            id: 2,
            name: "Jane Smith".to_string(),
            email: "jane@example.com".to_string(),
            role: "Editor".to_string(),
            status: "Active".to_string(),
        },
        User {
            id: 3,
            name: "Bob Johnson".to_string(),
            email: "bob@example.com".to_string(),
            role: "Viewer".to_string(),
            status: "Inactive".to_string(),
        },
        User {
            id: 4,
            name: "Alice Williams".to_string(),
            email: "alice@example.com".to_string(),
            role: "Editor".to_string(),
            status: "Active".to_string(),
        },
        User {
            id: 5,
            name: "Charlie Brown".to_string(),
            email: "charlie@example.com".to_string(),
            role: "Viewer".to_string(),
            status: "Active".to_string(),
        },
    ]);

    let users_list = users.read();

    rsx! {
        div {
            class: "users-page",

            div {
                style: "display: flex; justify-content: space-between; align-items: center; margin-bottom: 2rem;",

                div {
                    h1 { style: "font-size: 2rem; margin: 0 0 0.5rem 0; color: #2c3e50;", "User Management" }
                    p { style: "color: #7f8c8d; margin: 0;", "Manage and monitor all users in the system" }
                }

                button {
                    style: "padding: 0.75rem 1.5rem; background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); color: white; border: none; border-radius: 8px; font-weight: 600; cursor: pointer;",
                    "Add New User"
                }
            }

            // User Stats
            div {
                style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 1rem; margin-bottom: 2rem;",
                UserStatCard { label: "Total Users".to_string(), value: "5".to_string(), color: "#667eea".to_string() }
                UserStatCard { label: "Active".to_string(), value: "4".to_string(), color: "#43e97b".to_string() }
                UserStatCard { label: "Inactive".to_string(), value: "1".to_string(), color: "#f093fb".to_string() }
            }

            // Users Table
            div {
                class: "card",
                style: "background: white; border-radius: 12px; box-shadow: 0 2px 8px rgba(0,0,0,0.08); overflow: hidden;",

                div {
                    style: "padding: 1.5rem; border-bottom: 1px solid #e0e0e0;",
                    h2 { style: "font-size: 1.25rem; margin: 0; color: #2c3e50;", "All Users" }
                }

                div {
                    style: "overflow-x: auto;",
                    table {
                        style: "width: 100%; border-collapse: collapse;",
                        thead {
                            style: "background: #f8f9fa;",
                            tr {
                                th { style: "text-align: left; padding: 1rem 1.5rem; font-weight: 600; color: #2c3e50;", "ID" }
                                th { style: "text-align: left; padding: 1rem 1.5rem; font-weight: 600; color: #2c3e50;", "Name" }
                                th { style: "text-align: left; padding: 1rem 1.5rem; font-weight: 600; color: #2c3e50;", "Email" }
                                th { style: "text-align: left; padding: 1rem 1.5rem; font-weight: 600; color: #2c3e50;", "Role" }
                                th { style: "text-align: left; padding: 1rem 1.5rem; font-weight: 600; color: #2c3e50;", "Status" }
                                th { style: "text-align: left; padding: 1rem 1.5rem; font-weight: 600; color: #2c3e50;", "Actions" }
                            }
                        }

                        tbody {
                            {users_list.iter().enumerate().map(|(idx, user)| {
                                let status_bg = if user.status == "Active" { "#e8f5e9" } else { "#ffebee" };
                                let status_color = if user.status == "Active" { "#43e97b" } else { "#f44336" };
                                rsx! {
                                    tr {
                                        key: "{idx}",
                                        style: "border-top: 1px solid #e0e0e0;",
                                        td { style: "padding: 1rem 1.5rem;", "#{user.id}" }
                                        td { style: "padding: 1rem 1.5rem; font-weight: 500;", "{user.name}" }
                                        td { style: "padding: 1rem 1.5rem; color: #7f8c8d;", "{user.email}" }
                                        td {
                                            style: "padding: 1rem 1.5rem;",
                                            span {
                                                style: "padding: 0.25rem 0.75rem; background: #e3f2fd; color: #1976d2; border-radius: 12px; font-size: 0.75rem; font-weight: 600;",
                                                "{user.role}"
                                            }
                                        }
                                        td {
                                            style: "padding: 1rem 1.5rem;",
                                            span {
                                                style: "padding: 0.25rem 0.75rem; background: {status_bg}; color: {status_color}; border-radius: 12px; font-size: 0.75rem; font-weight: 600;",
                                                "{user.status}"
                                            }
                                        }
                                        td {
                                            style: "padding: 1rem 1.5rem;",
                                            div {
                                                style: "display: flex; gap: 0.5rem;",
                                                button {
                                                    style: "padding: 0.375rem 0.75rem; background: #667eea; color: white; border: none; border-radius: 4px; cursor: pointer; font-size: 0.75rem;",
                                                    "Edit"
                                                }
                                                button {
                                                    style: "padding: 0.375rem 0.75rem; background: #f44336; color: white; border: none; border-radius: 4px; cursor: pointer; font-size: 0.75rem;",
                                                    "Delete"
                                                }
                                            }
                                        }
                                    }
                                }
                            })}
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn UserStatCard(label: String, value: String, color: String) -> Element {
    rsx! {
        div {
            style: "background: white; padding: 1.25rem; border-radius: 8px; box-shadow: 0 2px 4px rgba(0,0,0,0.06); border-left: 4px solid {color};",
            p { style: "margin: 0 0 0.5rem 0; color: #7f8c8d; font-size: 0.875rem;", "{label}" }
            h3 { style: "margin: 0; font-size: 1.75rem; color: #2c3e50;", "{value}" }
        }
    }
}
