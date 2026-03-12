# Adding Authentication to RAVE

> **TL;DR:** Auth is commented out by default. Most side projects don't need it on day 1. Add it when you have users to protect.

This guide shows you how to add **session-based authentication** to your RAVE backend using:
- [`axum-login`](https://crates.io/crates/axum-login) — Auth layer for Axum
- [`tower-sessions`](https://crates.io/crates/tower-sessions) — Session management
- [`argon2`](https://crates.io/crates/argon2) — Password hashing (military grade)

---

## Step 1: Add Dependencies

Uncomment these in `backend/Cargo.toml`:

```toml
[dependencies]
# ... your existing deps ...

# Authentication (uncomment to enable)
axum-login = "0.16"
tower-sessions = { version = "0.13", features = ["memory"] }
tower-sessions-sqlx-store = { version = "0.14", features = ["sqlite"] }
argon2 = "0.5"
secrecy = "0.10"
rand = "0.8"
async-trait = "0.1"
```

Then run:
```bash
cd backend
cargo install sqlx-cli --no-default-features --features sqlite
sqlx migrate run
```

---

## Step 2: Add User Migration

Create `backend/migrations/20240102000000_add_users.sql`:

```sql
-- Users table for authentication
CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    username TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    email TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_users_username ON users(username);
CREATE INDEX IF NOT EXISTS idx_users_email ON users(email);
```

Run migrations:
```bash
sqlx migrate run
```

---

## Step 3: Add Auth Module

Create `backend/src/auth.rs`:

```rust
use argon2::{
    password_hash::SaltString,
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier
};
use axum_login::{
    tower_sessions::Session,
    AuthManager, AuthSession, Backend, Credentials, Error as LoginError, User as AuthUser
};
use sqlx::SqlitePool;
use thiserror::Error;

use crate::models::User;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("Invalid credentials")]
    InvalidCredentials,
    #[error("Username already exists")]
    UsernameExists,
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Password hashing error: {0}")]
    PasswordHash(#[from] argon2::password_hash::Error),
}

#[derive(Clone)]
pub struct AuthBackend {
    db: SqlitePool,
}

impl AuthBackend {
    pub fn new(db: SqlitePool) -> Self {
        Self { db }
    }

    /// Register a new user
    pub async fn register(
        &self,
        username: String,
        password: String,
    ) -> Result<User, AuthError> {
        // Hash password with Argon2
        let salt = SaltString::generate(&mut rand::thread_rng());
        let argon2 = Argon2::default();
        let password_hash = argon2
            .hash_password(password.as_bytes(), &salt)?
            .to_string();

        // Insert user
        let user = sqlx::query_as::<_, User>(
            "INSERT INTO users (username, password_hash) VALUES (?, ?) RETURNING *",
        )
        .bind(&username)
        .bind(&password_hash)
        .fetch_one(&self.db)
        .await
        .map_err(|e| {
            if e.to_string().contains("UNIQUE constraint failed") {
                AuthError::UsernameExists
            } else {
                AuthError::Database(e)
            }
        })?;

        Ok(user)
    }
}

#[async_trait::async_trait]
impl Backend for AuthBackend {
    type User = User;
    type Error = AuthError;

    /// Get user by ID (called on every request to validate session)
    async fn get_user(&self, user_id: Option<i64>) -> Result<Option<Self::User>, Self::Error> {
        let Some(user_id) = user_id else {
            return Ok(None);
        };

        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE id = ?",
        )
        .bind(user_id)
        .fetch_optional(&self.db)
        .await?;

        Ok(user)
    }

    /// Authenticate user (called during login)
    async fn authenticate(&self, creds: Credentials) -> Result<Option<Self::User>, Self::Error> {
        // Find user by username
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE username = ?",
        )
        .bind(&creds.key)
        .fetch_optional(&self.db)
        .await?;

        let Some(user) = user else {
            // Don't reveal if user exists (timing attack prevention)
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            return Ok(None);
        };

        // Verify password
        let parsed_hash = PasswordHash::new(&user.password_hash)?;
        let argon2 = Argon2::default();

        match argon2.verify_password(creds.password.as_bytes(), &parsed_hash) {
            Ok(_) => Ok(Some(user)),
            Err(_) => Ok(None),
        }
    }
}

pub type AppAuthSession = AuthSession<AuthBackend>;

/// Logout helper
pub async fn logout(
    mut auth_session: AppAuthSession,
) -> Result<(), axum_login::tower_sessions::session::Error> {
    auth_session.logout().await
}
```

---

## Step 4: Update User Model

Add `#[ts(skip)]` to `password_hash` in `backend/src/models.rs`:

```rust
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS)]
#[ts(export, export_to = "../../frontend/src/bindings/")]
pub struct User {
    pub id: i64,
    pub username: String,
    #[ts(skip)]  // ← Don't export password_hash to TypeScript!
    pub password_hash: String,
    pub email: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// DTO for frontend (no password hash)
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../frontend/src/bindings/")]
pub struct UserDto {
    pub id: i64,
    pub username: String,
    pub email: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl From<User> for UserDto {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            username: user.username,
            email: user.email,
            created_at: user.created_at,
        }
    }
}

// Auth request types
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../frontend/src/bindings/")]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../frontend/src/bindings/")]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
}
```

---

## Step 5: Create Auth Routes

Create `backend/src/api/auth.rs`:

```rust
use axum::{
    extract::State,
    http::StatusCode,
    routing::post,
    Json, Router,
};
use axum_login::AuthSession;

use crate::auth::{AuthBackend, AppAuthSession};
use crate::db::DbPool;
use crate::models::{
    ApiResponse, LoginRequest, RegisterRequest, UserDto,
};

pub fn router(db: DbPool) -> Router {
    let auth_backend = AuthBackend::new(db.clone());

    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/logout", post(logout))
        .route("/me", get(get_current_user))
        .layer(axum_login::AuthManagerLayer::new(auth_backend))
}

async fn register(
    State(db): State<DbPool>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<ApiResponse<UserDto>>, (StatusCode, Json<ApiResponse<()>>)> {
    let auth_backend = AuthBackend::new(db);

    match auth_backend.register(req.username, req.password).await {
        Ok(user) => Ok(Json(ApiResponse::success(UserDto::from(user)))),
        Err(AuthError::UsernameExists) => Err((
            StatusCode::CONFLICT,
            Json(ApiResponse::error("Username already exists")),
        )),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(e.to_string())),
        )),
    }
}

async fn login(
    mut auth_session: AppAuthSession,
    Json(req): Json<LoginRequest>,
) -> Result<Json<ApiResponse<UserDto>>, (StatusCode, Json<ApiResponse<()>>)> {
    match auth_session.authenticate(req.username.clone(), req.password).await {
        Ok(Some(user)) => {
            if let Err(e) = auth_session.login(&user).await {
                return Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponse::error(format!("Session error: {}", e))),
                ));
            }
            Ok(Json(ApiResponse::success(UserDto::from(user))))
        }
        Ok(None) | Err(_) => Err((
            StatusCode::UNAUTHORIZED,
            Json(ApiResponse::error("Invalid username or password")),
        )),
    }
}

async fn logout(
    mut auth_session: AppAuthSession,
) -> Result<Json<ApiResponse<()>>, (StatusCode, Json<ApiResponse<()>>)> {
    match auth_session.logout().await {
        Ok(_) => Ok(Json(ApiResponse::success(()))),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Logout error: {}", e))),
        )),
    }
}

async fn get_current_user(
    auth_session: AppAuthSession,
) -> Result<Json<ApiResponse<UserDto>>, (StatusCode, Json<ApiResponse<()>>)> {
    match auth_session.user {
        Some(user) => Ok(Json(ApiResponse::success(UserDto::from(user)))),
        None => Err((
            StatusCode::UNAUTHORIZED,
            Json(ApiResponse::error("Not authenticated")),
        )),
    }
}
```

---

## Step 6: Wire It Up in main.rs

Update `backend/src/main.rs`:

```rust
mod api;
mod auth;
mod db;
mod models;

use axum::{routing::get, Json, Router};
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tower_http::services::ServeDir;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::db::{create_pool, run_migrations};
use crate::models::ApiResponse;

#[tokio::main]
async fn main() {
    // ... your existing setup ...

    let pool = create_pool(&database_url)
        .await
        .expect("Failed to create pool");

    run_migrations(&pool)
        .await
        .expect("Failed to run migrations");

    // Setup session store
    use tower_sessions_sqlx_store::SqliteSessionStore;
    use tower_sessions::SessionManagerLayer;
    use secrecy::Secret;

    let session_store = SqliteSessionStore::new(pool.clone());
    session_store.migrate().await.unwrap();

    let session_layer = SessionManagerLayer::new(session_store)
        .with_secure(true)
        .with_private(Secret::new(
            std::env::var("SESSION_SECRET")
                .unwrap_or_else(|_| "change-this-in-production".to_string())
                .as_bytes()
                .to_vec(),
        ));

    // Build API router with auth
    let api_router = Router::new()
        .route("/health", get(health_check))
        .nest("/auth", api::auth::router(pool.clone()))
        .nest("/items", api::items::router(pool.clone()))  // Your protected routes
        .layer(cors.clone())
        .layer(TraceLayer::new_for_http())
        .layer(session_layer)  // ← Add session layer
        .with_state(pool);

    // ... rest of your app setup ...
}
```

---

## Step 7: Protect Routes

Example of protecting your API routes:

```rust
use axum_login::AuthSession;
use crate::auth::AppAuthSession;

async fn create_item(
    auth_session: AppAuthSession,  // ← Require auth
    State(db): State<SqlitePool>,
    Json(req): Json<CreateItem>,
) -> Result<Json<ApiResponse<Item>>, (StatusCode, Json<ApiResponse<()>>)> {
    // Check if user is logged in
    let Some(user) = auth_session.user else {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(ApiResponse::error("Not authenticated")),
        ));
    };

    // Now you can access user.id, user.username, etc.
    let item = sqlx::query_as::<_, Item>(
        "INSERT INTO items (name, user_id) VALUES (?, ?) RETURNING *",
    )
    .bind(&req.name)
    .bind(user.id)  // ← Associate with logged-in user
    .fetch_one(&db)
    .await
    .map_err(|e| (/* error handling */))?;

    Ok(Json(ApiResponse::success(item)))
}
```

---

## Step 8: Frontend Integration

Add to `frontend/src/lib/api.ts`:

```typescript
export async function login(username: string, password: string) {
  const res = await fetch('/api/auth/login', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ username, password }),
    credentials: 'include',  // ← Important for cookies!
  });
  return res.json();
}

export async function register(username: string, password: string) {
  const res = await fetch('/api/auth/register', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ username, password }),
    credentials: 'include',
  });
  return res.json();
}

export async function logout() {
  const res = await fetch('/api/auth/logout', {
    method: 'POST',
    credentials: 'include',
  });
  return res.json();
}

export async function getCurrentUser() {
  const res = await fetch('/api/auth/me', {
    credentials: 'include',
  });
  return res.json();
}
```

Frontend usage:

```tsx
import { useState, useEffect } from 'react';
import { login, logout, getCurrentUser } from './lib/api';
import type { UserDto } from './bindings/models';

function App() {
  const [user, setUser] = useState<UserDto | null>(null);

  useEffect(() => {
    getCurrentUser().then(res => {
      if (res.success) setUser(res.data);
    });
  }, []);

  const handleLogin = async (e: React.FormEvent) => {
    e.preventDefault();
    const res = await login(username, password);
    if (res.success) setUser(res.data);
  };

  const handleLogout = async () => {
    await logout();
    setUser(null);
  };

  if (!user) {
    return <LoginForm onSubmit={handleLogin} />;
  }

  return (
    <div>
      <p>Welcome, {user.username}!</p>
      <button onClick={handleLogout}>Logout</button>
    </div>
  );
}
```

---

## Step 9: Environment Variables

Create `backend/.env`:

```bash
DATABASE_URL=sqlite:./data.db?mode=rwc
SESSION_SECRET=your-very-secure-random-string-here
PORT=3000
```

Generate a secure secret:
```bash
# macOS
openssl rand -hex 32

# Linux
openssl rand -hex 32

# Or use 1password / bitwarden to generate
```

**In production:** Never use the default. Always generate a random secret.

---

## Security Checklist

- [ ] `SESSION_SECRET` is randomly generated (not default)
- [ ] Passwords hashed with Argon2 (done automatically)
- [ ] `password_hash` has `#[ts(skip)]` (never sent to frontend)
- [ ] HTTPS in production (session cookies need secure transport)
- [ ] Rate limiting on login endpoint (prevent brute force)
- [ ] SQL injection prevented (using sqlx, you're safe)

---

## Common Issues

### "Session not persisting"

Make sure `credentials: 'include'` is in all your fetch calls.

### "User not authenticated after login"

Check that `session_layer` is added to your router **before** the routes.

### "Password hash verification fails"

Ensure you're using the same Argon2 settings for hashing and verification (defaults work fine).

### "401 on protected routes"

Check that `auth_session.user` is being checked properly. Debug with `tracing::info!("{:?}", auth_session.user)`.

---

## Next Steps

Now that you have auth:

1. **Email verification** — Add `verified` boolean to users table
2. **Password reset** — Generate token, email link, reset form
3. **OAuth** — Use [axum-login](https://github.com/gburtini/axum-login) examples for Google/GitHub
4. **2FA** — Add TOTP with [totp-rs](https://crates.io/crates/totp-rs)
5. **Role-based access** — Add `role` column, check in route handlers

---

## Resources

- [axum-login docs](https://docs.rs/axum-login/latest/axum_login/)
- [tower-sessions docs](https://docs.rs/tower-sessions/latest/tower_sessions/)
- [Argon2 RFC](https://datatracker.ietf.org/doc/html/rfc9106) — Why it's the best password hash
- [OWASP Auth Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Authentication_Cheat_Sheet.html)

---

**Remember:** Add auth when you need it, not before. Your MVP doesn't need military-grade security on day 1. Ship first, secure later (but do secure it before you have real users).
