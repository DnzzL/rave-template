# Authentication Quick Reference

**Full guide:** See [AUTH.md](./AUTH.md) for detailed step-by-step instructions.

## Enable Auth in 5 Steps

### 1. Uncomment Dependencies (`backend/Cargo.toml`)

```toml
axum-login = "0.16"
tower-sessions = { version = "0.13", features = ["memory"] }
tower-sessions-sqlx-store = { version = "0.14", features = ["sqlite"] }
argon2 = "0.5"
secrecy = "0.10"
rand = "0.8"
async-trait = "0.1"
thiserror = "2"
```

### 2. Run Users Migration

```bash
sqlx migrate run
```

### 3. Add Session Layer to `main.rs`

```rust
use tower_sessions_sqlx_store::SqliteSessionStore;
use tower_sessions::SessionManagerLayer;
use secrecy::Secret;

let session_store = SqliteSessionStore::new(pool.clone());
session_store.migrate().await.unwrap();

let session_layer = SessionManagerLayer::new(session_store)
    .with_secure(true)
    .with_private(Secret::new(
        std::env::var("SESSION_SECRET")
            .unwrap_or_else(|_| "change-this".to_string())
            .as_bytes()
            .to_vec(),
    ));

// Add to your router
let app = Router::new()
    .nest("/api", api_router)
    .layer(session_layer);  // ← Add this
```

### 4. Protect Routes

```rust
use axum_login::AuthSession;

async fn protected_route(
    auth_session: AuthSession,
    // ... other params
) -> Result<Json<ApiResponse<T>>, (StatusCode, Json<ApiResponse<()>>)> {
    let Some(user) = auth_session.user else {
        return Err((StatusCode::UNAUTHORIZED, Json(ApiResponse::error("Not authenticated"))));
    };
    
    // user.id, user.username available
    Ok(Json(ApiResponse::success(data)))
}
```

### 5. Frontend Integration

```typescript
// Always include credentials for auth
const res = await fetch('/api/protected', {
  credentials: 'include',  // ← Required!
});
```

## API Endpoints

After following AUTH.md, you'll have:

| Method | Endpoint | Description |
|--------|----------|-------------|
| `POST` | `/api/auth/register` | Create user |
| `POST` | `/api/auth/login` | Login user |
| `POST` | `/api/auth/logout` | Logout user |
| `GET` | `/api/auth/me` | Get current user |

## Security Checklist

- [ ] Generate random `SESSION_SECRET` (not default)
- [ ] Passwords hashed with Argon2 (automatic)
- [ ] `password_hash` has `#[ts(skip)]` (never sent to frontend)
- [ ] HTTPS in production
- [ ] Rate limiting on `/api/auth/login`

## Common Issues

| Problem | Solution |
|---------|----------|
| Session not persisting | Add `credentials: 'include'` to fetch |
| 401 on protected routes | Check `auth_session.user` is Some |
| Login doesn't work | Ensure `session_layer` is added before routes |

## Resources

- [AUTH.md](./AUTH.md) — Complete guide
- [axum-login docs](https://docs.rs/axum-login)
- [OWASP Auth Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Authentication_Cheat_Sheet.html)
