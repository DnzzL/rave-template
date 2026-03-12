# RAVE Development Environment

## Prerequisites

- [devbox](https://www.jetify.com/docs/devbox/installing_devbox/) installed

## Getting Started

### 1. Start the devbox shell

```bash
devbox shell
```

This will install all required dependencies:
- Rust (stable)
- Node.js 22
- sqlx-cli
- SQLite
- **cargo-watch** (for hot reloading)

### 2. Run the scaffold

```bash
# Terminal 1: Backend (with hot reloading)
devbox run dev:backend:watch

# Terminal 2: Frontend
devbox run dev:frontend
```

### 3. Run the todo example

```bash
# Terminal 1: Backend (with hot reloading)
devbox run dev:examples:todo:backend:watch

# Terminal 2: Frontend
devbox run dev:examples:todo:frontend
```

## Available Commands

| Command | Description |
|---------|-------------|
| `devbox run dev:backend` | Run scaffold backend (one-time) |
| `devbox run dev:backend:watch` | Run scaffold backend with hot reloading ⭐ |
| `devbox run dev:frontend` | Run scaffold frontend |
| `devbox run dev:examples` | Start examples info message |
| `devbox run dev:examples:todo:backend` | Run todo app backend (one-time) |
| `devbox run dev:examples:todo:backend:watch` | Run todo app backend with hot reloading ⭐ |
| `devbox run dev:examples:todo:frontend` | Run todo app frontend |
| `devbox run build` | Build frontend for production |
| `devbox run test` | Run all tests |

## Hot Reloading

The `:watch` commands use [`cargo-watch`](https://crates.io/crates/cargo-watch) to automatically recompile and restart your backend whenever you save a `.rs` file.

**Benefits:**
- ✅ Automatic recompilation on file changes
- ✅ No manual restarts needed
- ✅ Fast iteration during development

**Usage:**
```bash
# Start backend with hot reloading
devbox run dev:examples:todo:backend:watch

# Now edit any .rs file in examples/todo-app/backend/src/
# The server will automatically restart!
```

## Manual Setup (without devbox)

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Node.js (via nvm recommended)
nvm install 22

# Install sqlx-cli and cargo-watch
cargo install sqlx-cli --no-default-features --features sqlite
cargo install cargo-watch

# Install SQLite
# macOS: brew install sqlite
# Linux: apt install sqlite3
```

Then run manually:
```bash
# Backend with hot reloading
cd examples/todo-app/backend
cargo watch -x run

# Frontend
cd examples/todo-app/frontend
npm run dev
```
