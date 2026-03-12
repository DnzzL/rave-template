# RAVE 🎸

**Rust + Axum + Vite + Everything (else you don't need)**

> "Another full-stack template?

Yes. But this one ships in **minutes**, not days. And your backend won't make you cry at 3 AM.

---

## 🎯 The Pitch (TL;DR)

**RAVE** is a monorepo template for building full-stack apps when you want:
- ✅ **Type-safe APIs** (Rust structs → TypeScript, automatically)
- ✅ **Blazingly fast backend** (Axum 0.8 + SQLite, because PostgreSQL is overkill for your side project)
- ✅ **Hot reloading** (cargo-watch included, your future self says thanks)
- ✅ **Zero config** (devbox shell && you're coding)
- ✅ **Actually simple** (no Kubernetes degree required)

**Not for:** Enterprise microservices and blockchain.

**Perfect for:** Micro-SaaS, side projects, MVPs, and proving your idea doesn't suck before rewriting it countless times.

---

## 🎤 Why "RAVE"?

Because we're:
- 🎸 **R**ust (the backend that says "no" to null pointer exceptions)
- 🎹 **A**xum (web framework that doesn't require a PhD)
- 🎺 **V**ite (frontend build tool that's fast)
- 🥁 **E**verything else (SQLite, TypeScript, and good decisions)

*Inspired by the **BHVR Stack** (Bun, Hono, Vite, React) — if they threw a party and Rust was the sober friend driving everyone home.*

---

## 🚀 Quick Start (Under 2 Minutes)

### The "I Trust You" Method

```bash
# Clone
git clone https://github.com/yourusername/rave-template.git
cd rave-template

# Enter the rave
devbox shell

# Start the party (backend with hot reloading)
devbox run dev:examples:todo:backend:watch

# In another terminal (frontend)
devbox run dev:examples:todo:frontend
```

**That's it.** Your todo app is now running at:
- 🎯 **Frontend:** http://localhost:5173
- 🎯 **Backend:** http://localhost:3000/api/todos
- 🎯 **Vibe:** Impeccable

### The "I Like Reading Docs" Method

See [DEVBOX.md](./DEVBOX.md) for every command, option, and incantation.

---

## 📦 What's Inside

```
rave-template/
├── backend/              # Your Rust fortress
│   ├── src/
│   │   ├── main.rs       # Axum server (SPA fallback included)
│   │   ├── models.rs     # Define types → auto TypeScript magic
│   │   ├── db.rs         # SQLite pool (WAL mode, fancy)
│   │   └── api/          # Your API routes go here
│   └── migrations/       # SQL migrations (yes, SQLite has those)
│
├── frontend/             # Your React playground
│   ├── src/
│   │   ├── App.tsx       # Starter component (delete and start fresh)
│   │   ├── lib/api.ts    # Typed fetch wrapper (no more `any`)
│   │   └── bindings/     # Auto-generated TypeScript (thank ts-rs)
│   └── vite.config.ts    # Proxy setup for local dev
│
└── examples/
    └── todo-app/         # Full working app (copy/paste starter)
        ├── backend/      # Complete CRUD with hot reloading
        └── frontend/     # React UI (inline styles, no judgment)
```

---

## 🎸 The Magic: Type Safety That Works

### 1. Define your model (Rust)

```rust
// backend/src/models.rs
#[derive(TS)]  // ← This is the magic
#[ts(export, export_to = "../../frontend/src/bindings/")]
pub struct Todo {
    pub id: i64,
    pub title: String,
    pub completed: bool,
}
```

### 2. Run `cargo test`

```bash
cd backend
cargo test
```

### 3. Use in frontend (TypeScript)

```typescript
// frontend/src/App.tsx
import type { Todo } from './bindings/models'

async function getTodos(): Promise<Todo[]> {
  const res = await fetch('/api/todos')
  return res.json()  // ← Fully typed, no lies
}
```

**No manual type syncing. No "let me check what the backend returns". No more `any`.**

---

## 🛠️ Tech Stack (The "Why" Behind Each Choice)

| Layer | Tech | Why We Chose It |
|-------|------|-----------------|
| **Backend** | Axum 0.8 | Fastest async web framework in Rust. New route syntax. |
| **Database** | SQLite (sqlx) | 99% of apps don't need PostgreSQL. WAL mode = concurrent reads. |
| **Frontend** | Vite + React | Fastest DX. Zero config. Everyone knows React. |
| **Type Safety** | ts-rs 10 | Rust structs → TypeScript. Automatically. Like magic. |
| **Dev Experience** | cargo-watch | Hot reloading for Rust. Edit file → server restarts. |
| **Environment** | devbox | Reproducible dev env. No "works on my machine". |

### What We Left Out (On Purpose)

- ❌ **Kubernetes** (you don't need it)
- ❌ **Message queues** (you don't need it)
- ❌ **Microservices** (you *definitely* don't need it)
- ❌ **Complex auth** (add when you have users to authenticate)
- ❌ **GraphQL** (REST for CRUD, you're welcome)

---

## 🎪 Development Workflow

### Hot Reloading (The Best Feature)

```bash
# Terminal 1: Backend (watches .rs files)
devbox run dev:examples:todo:backend:watch

# Edit any file in examples/todo-app/backend/src/
# → Server automatically restarts
# → No manual Cmd+C, Cmd+V ritual

# Terminal 2: Frontend (Vite HMR)
devbox run dev:examples:todo:frontend

# Edit any .tsx file
# → Browser automatically refreshes
# → State preserved (usually)
```

### Type Sync Workflow

```bash
# 1. Change a model in backend/src/models.rs
# 2. Run:
cd backend && cargo test
# 3. TypeScript types regenerated in frontend/src/bindings/
# 4. Frontend now has new types (check for red squiggles)
```

---

## 📋 API Structure (The Boring Stuff That Matters)

All endpoints return a consistent format:

```json
{
  "success": true,
  "data": { ... },
  "message": null
}
```

**Error response:**
```json
{
  "success": false,
  "data": null,
  "message": "Something went wrong"
}
```

**Todo example endpoints:**
| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/api/todos` | List all todos |
| `POST` | `/api/todos` | Create a todo |
| `PUT` | `/api/todos/{id}` | Update a todo |
| `DELETE` | `/api/todos/{id}` | Delete a todo |

---

## 🎟️ Production Deploy (When You Actually Ship)

### 1. Build frontend

```bash
cd frontend
npm run build
# Output: dist/ folder with your React app
```

### 2. Build backend

```bash
cd backend
cargo build --release
# Output: target/release/rave-backend
```

### 3. Deploy anywhere

```bash
# Copy to server
scp target/release/rave-backend your-server:/app/
scp -r frontend/dist your-server:/app/

# Run (SQLite file created automatically)
DATABASE_URL=sqlite:./app.db ./rave-backend
```

**That's it.** Axum serves the `dist/` folder as static files. No Nginx config. No CDN setup. No Docker (unless you want it).

---

## 🔐 Need Authentication?

See **[AUTH.md](./AUTH.md)** for a complete guide to adding:
- User registration & login
- Session management
- Password hashing with Argon2
- Protected routes

**Quick enable:** Uncomment auth deps in `backend/Cargo.toml`, run migrations, follow the guide.

---

## 🎭 Examples

### todo-app (Included)

A complete CRUD app with:
- ✅ Create todos
- ✅ Toggle completion
- ✅ Delete todos
- ✅ Zero auth (add when needed)
- ✅ Inline styles (designers avert your eyes)

**Run it:**
```bash
devbox run dev:examples:todo:backend:watch
devbox run dev:examples:todo:frontend
```

**Build your own:**
1. Copy `examples/todo-app/` to `examples/my-saas/`
2. Change models in `backend/src/models.rs`
3. Update frontend in `frontend/src/App.tsx`
4. Ship and charge money

---

## 🤔 FAQ (Questions We Get)

### "Why SQLite? Won't it choke at scale?"

At what scale? Your MVP with 12 users? SQLite handles **millions** of rows. By the time you outgrow it, you'll have revenue to hire a database engineer.

### "Where's the authentication?"

See **[AUTH.md](./AUTH.md)** for a complete step-by-step guide to adding:
- User registration & login
- Session management with `tower-sessions`
- Password hashing with Argon2
- Protected routes
- Frontend integration

We don't include auth by default because **most side projects fail before they need login**. Add it when you have users to protect, not before.

### "Can I use Vue/Svelte/Solid?"

Yes. Build your frontend to `dist/`, Axum serves it. The template uses React because that's what we know.

### "Is this production-ready?"

The code is solid. The architecture is sound. Whether *your app* is production-ready depends on your code, not the template.

### "Why not Next.js/Remix/Nuxt?"

You can! But then you're locked into that framework's backend. RAVE gives you a **real Rust backend** you can use for anything (APIs, webhooks, background jobs).

---

## 🙏 Credits & Inspiration

**BHVR Stack** — The original party starters. We're the Rust edition.
- [@raphaelbeech](https://x.com/raphaelbeech) for creating BHVR (Bun, Hono, Vite, Radix, Drizzle)
- If you prefer TypeScript everywhere, go use their stack. It's fantastic.

**Libraries that do the heavy lifting:**
- [Axum](https://github.com/tokio-rs/axum) — Web framework that doesn't fight you
- [ts-rs](https://github.com/Aleph-Alpha/ts-rs) — The type safety glue
- [sqlx](https://github.com/launchbadge/sqlx) — Compile-time checked SQL
- [cargo-watch](https://github.com/watchexec/cargo-watch) — Hot reloading hero

---

## 🎫 License

MIT — Do whatever you want. Sell your SaaS. Get rich. Name your yacht "RAVE".

---

## 🚨 Ready to Rave?

```bash
git clone https://github.com/yourusername/rave-template.git
cd rave-template
devbox shell
devbox run dev:examples:todo:backend:watch
devbox run dev:examples:todo:frontend
```

**Now go build something.** The world doesn't need another todo app, but it might need *your* idea.

---

**Made with 🦀 Rust, ⚡ Vite, and ☕ Coffee**
