# WARP.md

This file provides guidance to WARP (warp.dev) when working with code in this repository.

## Project Overview

This is a **Loco.rs web framework** project - a Rust-based web and API framework similar to Ruby on Rails. The project is named "smyapp" and is set up as a SaaS starter with session management capabilities using axum_session.

## Development Commands

### Core Development
```bash
# Start the development server (runs on http://localhost:6150 by default)
cargo loco start

# Watch for changes and restart automatically
cargo loco watch

# Build the project
cargo build

# Run tests
cargo test

# Check code without building
cargo check
```

### Loco-specific Commands
```bash
# Show all available routes
cargo loco routes

# Show middleware stack
cargo loco middleware

# Run custom tasks
cargo loco task <task_name>

# Run scheduler
cargo loco scheduler

# Code generation
cargo loco generate <generator> <args>

# Validate configuration
cargo loco doctor

# Show app version
cargo loco version
```

### Testing
```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test <test_name>
```

### Code Quality
```bash
# Format code (configured with max_width = 100)
cargo fmt

# Lint code
cargo clippy

# Check for security vulnerabilities
cargo audit
```

## Architecture Overview

### Project Structure
- **`src/app.rs`**: Main application bootstrap and configuration
- **`src/controllers/`**: HTTP request handlers (MVC controllers)
  - `home.rs`: API endpoints under `/api/`
  - `mysession.rs`: Session management endpoints under `/mysessions/`
- **`src/views/`**: Response data structures and serialization
- **`src/tasks/`**: Background tasks and scheduled jobs
- **`src/initializers/`**: Application initialization logic
- **`src/data/`**: Data models and database interactions
- **`config/`**: Environment-specific configuration files
- **`tests/`**: Test modules

### Key Architectural Patterns

**MVC Pattern**: The application follows a Model-View-Controller architecture:
- Controllers handle HTTP requests and responses
- Views format response data
- Models (in `data/`) handle database interactions

**Session Management**: The application uses `axum_session` with a custom session store configured in the `after_routes` hook in `app.rs`. Sessions are stored in a "sessions_table".

**Routing**: Routes are defined in individual controller modules and combined in `app.rs`. The application includes:
- Default Loco routes (health checks, etc.)
- API routes under `/api/` prefix
- Session routes under `/mysessions/` prefix

**Configuration**: Environment-specific configs in YAML format under `config/`:
- `development.yaml`: Development server runs on port 6150
- `test.yaml`: Test environment configuration

### Binary Targets
- **`smyapp-cli`**: Main application binary (default run target)
- **`tool`**: Additional tooling binary

### Dependencies Note
- Uses Loco.rs v0.16 as the core framework
- Axum for HTTP handling
- Tokio for async runtime
- Session management via `axum_session`
- Testing with `rstest`, `insta`, and `serial_test`

### Environment Configuration
The development server defaults to:
- Port: 6150 (configurable in `config/development.yaml`)
- Host: localhost
- Log level: debug
- Format: compact logging