# Documentation Structure

This template includes comprehensive documentation for different use cases:

## Core Docs

| File | Purpose | When to Read |
|------|---------|--------------|
| **README.md** | Main guide, quick start, overview | First time setup |
| **DEVBOX.md** | Devbox environment setup | Using devbox for dev |
| **AUTH.md** | Complete authentication guide | Ready to add login |
| **AUTH_QUICK.md** | Auth quick reference | Need auth cheatsheet |

## Quick Navigation

### Getting Started (Day 1)
1. Read [README.md](../README.md) — The pitch, quick start, structure
2. Run `devbox shell` — Install all dependencies
3. Run the todo example — See it working

### Adding Features (Week 1+)
- **Type-safe APIs:** See README.md "The Magic: Type Safety" section
- **Authentication:** See [AUTH.md](../AUTH.md) for complete guide
- **Production deploy:** See README.md "Production Deploy" section

### When You Need Auth

**Don't add auth on day 1.** Most side projects fail before they need login.

When you're ready:
1. Read [AUTH.md](../AUTH.md) — Complete step-by-step guide
2. Or [AUTH_QUICK.md](../AUTH_QUICK.md) — Quick reference if you've done this before

### Devbox Setup

If using devbox (recommended):
1. Read [DEVBOX.md](../DEVBOX.md) — Environment setup
2. `devbox shell` — Enter dev environment
3. `devbox run dev:backend:watch` — Start with hot reloading

---

## File Locations

```
rave-template/
├── README.md           ← Start here
├── DEVBOX.md           ← Devbox setup
├── AUTH.md             ← Auth complete guide
├── AUTH_QUICK.md       ← Auth quick reference
├── backend/
│   ├── Cargo.toml      ← Uncomment auth deps here
│   ├── migrations/
│   │   ├── 20240101_init.sql      ← Items table
│   │   └── 20240102_add_users.sql ← Users table (for auth)
│   └── src/
│       ├── auth.rs     ← Auth module (uncomment when ready)
│       └── models.rs   ← Add User model here
└── frontend/
    └── src/
        └── bindings/   ← Auto-generated types
```

---

## Support

- **Bug report:** [GitHub Issues](https://github.com/yourusername/rave-template/issues)
- **Question:** [Discussions](https://github.com/yourusername/rave-template/discussions)
- **Coffee:** [Buy me a coffee](https://your-link.com) (optional but appreciated)
