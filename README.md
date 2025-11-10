# Dioxus Admin Dashboard

A modern, responsive admin dashboard built with Dioxus 0.6 and Rust.

## Features

- **Dashboard Page**: Overview with statistics cards and activity feed
  - Real-time metrics display (Total Users, Revenue, Active Sessions, Conversion Rate)
  - Recent activity timeline
  - Quick action buttons

- **User Management**: Complete user administration interface
  - User list with sortable table
  - User statistics overview
  - User actions (Edit, Delete)
  - Role and status management

- **Settings Page**: Application configuration
  - General settings (Site name, Language)
  - Notification preferences (Email, Push notifications)
  - Appearance settings (Dark mode)
  - Security options

- **Responsive Layout**:
  - Sidebar navigation with gradient styling
  - Header with search functionality
  - Clean, modern UI with card-based design

## Tech Stack

- **Framework**: Dioxus 0.6
- **Language**: Rust
- **Routing**: Dioxus Router 0.6
- **Platform**: Web (can be adapted for desktop)

## Project Structure

```
src/
├── main.rs              # Application entry point and routing
├── components/
│   ├── mod.rs          # Component module exports
│   ├── layout.rs       # Main layout component
│   ├── sidebar.rs      # Sidebar navigation
│   └── header.rs       # Header component
├── pages/
│   ├── mod.rs          # Page module exports
│   ├── dashboard.rs    # Dashboard page
│   ├── users.rs        # User management page
│   └── settings.rs     # Settings page
└── assets/
    └── style.css       # Global CSS styles
```

## Getting Started

### Prerequisites

- Rust (latest stable version)
- Cargo

### Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd dioxus-admin-dashboard
```

2. Build the project:
```bash
cargo build --release
```

3. Run the application:
```bash
cargo run --release
```

## Development

To run in development mode with hot-reloading:

```bash
cargo run
```

## Building for Production

```bash
cargo build --release
```

The optimized binary will be available in `target/release/`.

## Screenshots

### Dashboard
- Real-time statistics cards
- Activity feed
- Quick actions panel

### User Management
- Comprehensive user table
- User statistics
- CRUD operations

### Settings
- General configuration
- Notification preferences
- Appearance customization
- Security settings

## Customization

### Styling
The application uses inline styles with CSS-in-Rust approach. Colors and themes can be customized by modifying the style attributes in component files.

### Adding New Pages
1. Create a new component in `src/pages/`
2. Add the route in `src/main.rs`
3. Add navigation link in `src/components/sidebar.rs`

## License

MIT

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.
