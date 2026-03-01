# Actix-Web + SQLx auth example

This document contains a working example (opinionated) of authentication with:

- JWT access tokens (jsonwebtoken crate, RS256)
- Opaque refresh tokens (secure random), rotated and stored hashed
- Refresh token rotation with reuse detection (refresh_token_history + sessions)
- PostgreSQL via `sqlx`
- Actix Web endpoints: `/auth/register`, `/auth/login`, `/auth/logout`, `/auth/me`, `/auth/refresh`
- A token table for more general-purpose tokens
- A React + TypeScript `AuthProvider` and an Axios wrapper that handles refresh on 401

---

> **Notes**: This is a focused example to get you started. It shows the key pieces and patterns; you will want to harden, test, and adapt to your project's structure. Secret management, logging, rate-limiting, MFA, and production key rotation aren't fully implemented here — but hooks are shown.

---

## Cargo.toml (dependencies)

```toml
[package]
name = "actix_auth_example"
version = "0.1.0"
edition = "2021"

[dependencies]
actix-web = "4"
actix-rt = "2"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
sqlx = { version = "0.6", features = ["postgres", "runtime-tokio-rustls", "uuid", "chrono"] }
uuid = { version = "1", features = ["v4"] }
rand = "0.8"
sha2 = "0.10"
hex = "0.4"
jsonwebtoken = "8"
chrono = { version = "0.4", features = ["serde"] }
argon2 = "0.4"
base64 = "0.21"
once = "0.1"

# Optional: for logging, tracing, env
tracing = "0.1"
tracing-subscriber = "0.3"
```

---

## SQL migrations (Postgres)

Create a migration file with the following SQL (adapt to your migration tool):

```sql
-- 20251125_create_auth_tables.sql

CREATE TABLE users (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  email text NOT NULL UNIQUE,
  password_hash text NOT NULL,
  created_at timestamptz DEFAULT now()
);

CREATE TABLE sessions (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  device_info text,
  ip_address inet,
  token_family_id uuid NOT NULL DEFAULT gen_random_uuid(),
  current_refresh_token_hash text,
  created_at timestamptz DEFAULT now(),
  last_used_at timestamptz DEFAULT now(),
  expires_at timestamptz,
  revoked boolean DEFAULT false,
  revoked_at timestamptz
);

CREATE TABLE refresh_token_history (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  session_id uuid NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
  token_hash text NOT NULL,
  created_at timestamptz DEFAULT now(),
  used boolean DEFAULT false,
  used_at timestamptz,
  replaced_by uuid NULL
);

-- General token table for other uses (password reset, email verification)
CREATE TABLE tokens (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id uuid REFERENCES users(id) ON DELETE CASCADE,
  token_type text NOT NULL,
  token_hash text NOT NULL,
  created_at timestamptz DEFAULT now(),
  expires_at timestamptz,
  consumed boolean DEFAULT false,
  consumed_at timestamptz
);

-- Indexes
CREATE INDEX idx_sessions_user_id ON sessions(user_id);
CREATE INDEX idx_refresh_history_token_hash ON refresh_token_history(token_hash);
CREATE INDEX idx_tokens_token_hash ON tokens(token_hash);
```

---

## Configuration (env)

You'll need some environment variables (use dotenv or other):

```text
DATABASE_URL=postgres://user:pass@localhost/db
JWT_PRIVATE_KEY_PEM_PATH=./keys/private.pem
JWT_PUBLIC_KEY_PEM_PATH=./keys/public.pem
JWT_ISSUER=https://auth.example.com
JWT_AUDIENCE=my-api
ACCESS_TOKEN_EXP_MIN=15
REFRESH_TOKEN_TTL_DAYS=30
REFRESH_TOKEN_HASH_SECRET=some-long-secret
COOKIE_DOMAIN=localhost
FRONTEND_ORIGIN=http://localhost:3000
```

`REFRESH_TOKEN_HASH_SECRET` is used to HMAC/hash refresh tokens before storing. Keep it secret.

---

## Rust: main.rs + modules

The example below contains a simplified organization: `main.rs` wires Actix, DB pool, and routes. The `auth` module implements endpoints and helpers.

### `src/main.rs`

```rust
use actix_web::{web, App, HttpServer, middleware::Logger};
use sqlx::PgPool;
use std::env;

mod auth;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt::init();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPool::connect(&database_url).await.expect("Failed to connect to DB");

    let bind = "127.0.0.1:8080";
    println!("Listening on {}", bind);
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap(Logger::default())
            .service(web::scope("/auth").configure(auth::routes))
    })
    .bind(bind)?
    .run()
    .await
}
```

### `src/auth/mod.rs`

```rust
use actix_web::{web, HttpResponse, Responder};

mod handlers;
mod models;
mod jwt;
mod util;

pub use handlers::*;

pub fn routes(cfg: &mut web::ServiceConfig) {
    cfg.service(web::resource("/register").route(web::post().to(handlers::register)));
    cfg.service(web::resource("/login").route(web::post().to(handlers::login)));
    cfg.service(web::resource("/logout").route(web::post().to(handlers::logout)));
    cfg.service(web::resource("/me").route(web::get().to(handlers::me)));
    cfg.service(web::resource("/refresh").route(web::post().to(handlers::refresh)));
}
```

### `src/auth/models.rs`

```rust
use serde::{Serialize, Deserialize};
use chrono::{Utc, Duration, DateTime};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub expires_in: i64,
}

#[derive(Debug)]
pub struct User {
    pub id: Uuid,
    pub email: String,
}
```

### `src/auth/util.rs` (helpers: token gen, hashing):

```rust
use rand::RngCore;
use sha2::{Sha256, Digest};
use hex::encode as hex_encode;
use base64::{engine::general_purpose, Engine as _};
use std::env;

pub fn gen_refresh_token() -> String {
    let mut buf = [0u8; 64];
    rand::rngs::OsRng.fill_bytes(&mut buf);
    general_purpose::URL_SAFE_NO_PAD.encode(&buf)
}

pub fn hash_refresh_token(token: &str) -> String {
    // HMAC-like: H = SHA256(secret || token)
    let secret = env::var("REFRESH_TOKEN_HASH_SECRET").expect("REFRESH_TOKEN_HASH_SECRET env");
    let mut hasher = Sha256::new();
    hasher.update(secret.as_bytes());
    hasher.update(token.as_bytes());
    hex_encode(hasher.finalize())
}

pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    let salt: [u8; 16] = rand::random();
    let salt_b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&salt);
    let config = argon2::Config::default();
    let hash = argon2::hash_encoded(password.as_bytes(), salt_b64.as_bytes(), &config)?;
    Ok(hash)
}

pub fn verify_password(hash: &str, password: &str) -> Result<bool, argon2::password_hash::Error> {
    Ok(argon2::verify_encoded(hash, password.as_bytes())?)
}
```

### `src/auth/jwt.rs`

```rust
use jsonwebtoken::{EncodingKey, DecodingKey, Header, Validation, encode, decode, TokenData};
use serde::{Serialize, Deserialize};
use chrono::{Utc, Duration};
use std::env;
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub iss: String,
    pub sub: String,
    pub aud: String,
    pub exp: i64,
    pub iat: i64,
    pub jti: String,
    pub session_id: String,
}

fn load_private_key() -> EncodingKey {
    let path = env::var("JWT_PRIVATE_KEY_PEM_PATH").expect("JWT_PRIVATE_KEY_PEM_PATH");
    let pem = std::fs::read(path).expect("read private key");
    EncodingKey::from_rsa_pem(&pem).expect("invalid private key")
}

pub fn make_jwt(user_id: &str, session_id: &str) -> (String, i64) {
    let issuer = env::var("JWT_ISSUER").unwrap_or_else(|_| "example-issuer".into());
    let aud = env::var("JWT_AUDIENCE").unwrap_or_else(|_| "api".into());
    let ttl_min: i64 = env::var("ACCESS_TOKEN_EXP_MIN").unwrap_or_else(|_| "15".into()).parse().unwrap_or(15);
    let iat = Utc::now();
    let exp = iat + Duration::minutes(ttl_min);

    let claims = Claims {
        iss: issuer,
        sub: user_id.to_string(),
        aud: aud,
        exp: exp.timestamp(),
        iat: iat.timestamp(),
        jti: Uuid::new_v4().to_string(),
        session_id: session_id.to_string(),
    };

    let token = encode(&Header::new(jsonwebtoken::Algorithm::RS256), &claims, &load_private_key()).expect("JWT encode failed");
    (token, exp.timestamp())
}
```

### `src/auth/handlers.rs`

This file contains the endpoints and uses `sqlx::PgPool`. For brevity, error handling is simplified — adapt to your error types.

```rust
use actix_web::{web, HttpRequest, HttpResponse, HttpMessage, cookie::Cookie, http::header};
use sqlx::PgPool;
use serde_json::json;
use uuid::Uuid;
use chrono::{Utc, Duration};

use crate::auth::models::*;
use crate::auth::util::*;
use crate::auth::jwt::*;

pub async fn register(pool: web::Data<PgPool>, body: web::Json<RegisterRequest>, req: HttpRequest) -> HttpResponse {
    let email = body.email.to_lowercase();
    let password = &body.password;

    // Hash password
    let password_hash = match hash_password(password) {
        Ok(h) => h,
        Err(_) => return HttpResponse::InternalServerError().finish(),
    };

    // Insert user
    let user_id: Uuid = match sqlx::query_scalar!("INSERT INTO users (email, password_hash) VALUES ($1, $2) RETURNING id", email, password_hash)
        .fetch_one(pool.get_ref())
        .await
    {
        Ok(id) => id,
        Err(e) => {
            tracing::error!("user insert failed: {}", e);
            return HttpResponse::InternalServerError().finish();
        }
    };

    // Create session & tokens
    match create_session_and_issue_tokens(pool.get_ref(), user_id, None).await {
        Ok((token_resp, refresh_token)) => {
            // Set refresh token in cookie
            let cookie = Cookie::build("refresh_token", refresh_token)
                .http_only(true)
                .secure(false) // set true in prod
                .path("/")
                .finish();
            HttpResponse::Ok()
                .cookie(cookie)
                .json(json!({"access_token": token_resp.access_token, "expires_at": token_resp.expires_in}))
        }
        Err(_) => HttpResponse::InternalServerError().finish()
    }
}

pub async fn login(pool: web::Data<PgPool>, body: web::Json<LoginRequest>) -> HttpResponse {
    let email = body.email.to_lowercase();
    let password = &body.password;

    let row = sqlx::query!("SELECT id, password_hash FROM users WHERE email = $1", email)
        .fetch_one(pool.get_ref())
        .await;

    let (user_id, password_hash) = match row {
        Ok(r) => (r.id, r.password_hash),
        Err(_) => return HttpResponse::Unauthorized().finish(),
    };

    match verify_password(&password_hash, password) {
        Ok(true) => {
            match create_session_and_issue_tokens(pool.get_ref(), user_id, None).await {
                Ok((token_resp, refresh_token)) => {
                    let cookie = Cookie::build("refresh_token", refresh_token)
                        .http_only(true)
                        .secure(false) // true in prod
                        .path("/")
                        .finish();
                    HttpResponse::Ok().cookie(cookie).json(json!({"access_token": token_resp.access_token, "expires_at": token_resp.expires_in}))
                }
                Err(e) => {
                    tracing::error!("create_session error: {}", e);
                    HttpResponse::InternalServerError().finish()
                }
            }
        }
        _ => HttpResponse::Unauthorized().finish(),
    }
}

pub async fn logout(pool: web::Data<PgPool>, req: HttpRequest) -> HttpResponse {
    // Remove refresh token cookie and mark session revoked if we can find session via cookie
    if let Some(cookie) = req.cookie("refresh_token") {
        let refresh_token = cookie.value();
        let token_hash = hash_refresh_token(refresh_token);

        // find the history entry and then revoke the session
        if let Ok(row) = sqlx::query!("SELECT session_id FROM refresh_token_history WHERE token_hash = $1", token_hash)
            .fetch_one(pool.get_ref()).await
        {
            let session_id: Uuid = row.session_id;
            let _ = sqlx::query!("UPDATE sessions SET revoked = true, revoked_at = NOW() WHERE id = $1", session_id)
                .execute(pool.get_ref()).await;
        }
    }

    // Clear cookie
    let mut cookie = Cookie::named("refresh_token");
    cookie.make_removal();
    HttpResponse::Ok().cookie(cookie).finish()
}

pub async fn me(pool: web::Data<PgPool>, req: HttpRequest) -> HttpResponse {
    // Expect Authorization: Bearer <token>
    let auth = if let Some(h) = req.headers().get(header::AUTHORIZATION) { h.to_str().ok() } else { None };
    let token = match auth {
        Some(s) if s.starts_with("Bearer ") => &s[7..],
        _ => return HttpResponse::Unauthorized().finish(),
    };

    // decode JWT (for simplicity we skip validation step of jwk kid: choose DecodingKey::from_rsa_pem of public key)
    let pub_pem = std::fs::read(env!("JWT_PUBLIC_KEY_PEM_PATH")).expect("read pub key");
    let decoding = jsonwebtoken::DecodingKey::from_rsa_pem(&pub_pem).expect("decoding key");
    let validation = jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::RS256);
    let token_data = match jsonwebtoken::decode::<crate::auth::jwt::Claims>(token, &decoding, &validation) {
        Ok(data) => data,
        Err(_) => return HttpResponse::Unauthorized().finish(),
    };

    // fetch user by sub
    let user_id = token_data.claims.sub;
    let user_row = sqlx::query!("SELECT id, email FROM users WHERE id = $1", user_id)
        .fetch_one(pool.get_ref()).await;

    match user_row {
        Ok(r) => HttpResponse::Ok().json(json!({"id": r.id, "email": r.email})),
        Err(_) => HttpResponse::NotFound().finish(),
    }
}

pub async fn refresh(pool: web::Data<PgPool>, req: HttpRequest) -> HttpResponse {
    // Read refresh token from cookie
    let cookie = match req.cookie("refresh_token") {
        Some(c) => c,
        None => return HttpResponse::Unauthorized().finish(),
    };
    let refresh_token = cookie.value();
    let token_hash = hash_refresh_token(refresh_token);

    // Find token history
    let row = sqlx::query!("SELECT id, session_id, used FROM refresh_token_history WHERE token_hash = $1", token_hash)
        .fetch_optional(pool.get_ref()).await;

    match row {
        Ok(Some(r)) => {
            if r.used {
                // token reuse detected -> revoke family (session)
                // find session
                if let Ok(sess) = sqlx::query!("SELECT token_family_id, user_id FROM sessions WHERE id = $1", r.session_id)
                    .fetch_one(pool.get_ref()).await {
                    let family = sess.token_family_id;
                    let user_id = sess.user_id;
                    // revoke all sessions with same family or revoke all user sessions
                    let _ = sqlx::query!("UPDATE sessions SET revoked = true, revoked_at = NOW() WHERE token_family_id = $1", family)
                        .execute(pool.get_ref()).await;
                    tracing::warn!("refresh token reuse detected for user {}", user_id);
                }
                return HttpResponse::Unauthorized().finish();
            }

            // mark old token used
            let _ = sqlx::query!("UPDATE refresh_token_history SET used = true, used_at = NOW() WHERE id = $1", r.id)
                .execute(pool.get_ref()).await;

            // create new refresh token and store
            let new_refresh = gen_refresh_token();
            let new_hash = hash_refresh_token(&new_refresh);

            // insert new history row and update session current hash
            let new_row = sqlx::query!("INSERT INTO refresh_token_history (session_id, token_hash, created_at) VALUES ($1, $2, NOW()) RETURNING id", r.session_id, new_hash)
                .fetch_one(pool.get_ref()).await;

            if new_row.is_err() {
                return HttpResponse::InternalServerError().finish();
            }

            let _ = sqlx::query!("UPDATE sessions SET current_refresh_token_hash = $1, last_used_at = NOW() WHERE id = $2", new_hash, r.session_id)
                .execute(pool.get_ref()).await;

            // generate new JWT
            // get user id from session
            let sess = sqlx::query!("SELECT user_id FROM sessions WHERE id = $1", r.session_id).fetch_one(pool.get_ref()).await;
            if let Ok(sess_row) = sess {
                let user_id = sess_row.user_id;
                let (access_token, exp) = make_jwt(&user_id.to_string(), &r.session_id.to_string());
                let cookie = Cookie::build("refresh_token", new_refresh)
                    .http_only(true)
                    .secure(false)
                    .path("/")
                    .finish();
                return HttpResponse::Ok().cookie(cookie).json(json!({"access_token": access_token, "expires_at": exp}));
            }

            HttpResponse::InternalServerError().finish()
        }
        Ok(None) => HttpResponse::Unauthorized().finish(),
        Err(e) => {
            tracing::error!("db error: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

// helper to create session and issue initial tokens
pub async fn create_session_and_issue_tokens(pool: &PgPool, user_id: uuid::Uuid, device_info: Option<String>) -> Result<(TokenResponse, String), sqlx::Error> {
    // create session row
    let rec = sqlx::query!("INSERT INTO sessions (user_id, device_info, ip_address, expires_at) VALUES ($1, $2, NULL, NOW() + INTERVAL '30 days') RETURNING id, token_family_id", user_id, device_info)
        .fetch_one(pool).await?;
    let session_id: uuid::Uuid = rec.id;

    // create refresh token
    let refresh_token = gen_refresh_token();
    let refresh_hash = hash_refresh_token(&refresh_token);

    let hist = sqlx::query!("INSERT INTO refresh_token_history (session_id, token_hash) VALUES ($1, $2) RETURNING id", session_id, refresh_hash)
        .fetch_one(pool).await?;

    // update sessions.current_refresh_token_hash
    let _ = sqlx::query!("UPDATE sessions SET current_refresh_token_hash = $1 WHERE id = $2", refresh_hash, session_id)
        .execute(pool).await?;

    // issue jwt
    let (access_token, exp) = make_jwt(&user_id.to_string(), &session_id.to_string());
    Ok((TokenResponse { access_token, expires_in: exp }, refresh_token))
}
```

---

## React + TypeScript: AuthProvider + Axios wrapper

Place this in your React app. It stores the access token in memory and uses the refresh cookie automatically for refresh calls.

### `src/auth/AuthProvider.tsx`

```tsx
import React, { createContext, useContext, useState, useEffect } from 'react';
import api from '../lib/api'; // the axios wrapper we'll include below

type AuthContextType = {
  accessToken: string | null;
  setAccessToken: (t: string | null) => void;
  login: (email:string, password:string) => Promise<void>;
  logout: () => Promise<void>;
};

const AuthContext = createContext<AuthContextType | undefined>(undefined);

export const AuthProvider: React.FC<{children:any}> = ({children}) => {
  const [accessToken, setAccessToken] = useState<string | null>(null);

  // Try to refresh on mount (if refresh cookie exists)
  useEffect(() => {
    (async () => {
      try {
        const resp = await api.post('/auth/refresh');
        setAccessToken(resp.data.access_token);
      } catch (e) {
        setAccessToken(null);
      }
    })();
  }, []);

  const login = async (email:string, password:string) => {
    const resp = await api.post('/auth/login', { email, password });
    setAccessToken(resp.data.access_token);
  };

  const logout = async () => {
    await api.post('/auth/logout');
    setAccessToken(null);
  };

  return (
    <AuthContext.Provider value={{ accessToken, setAccessToken, login, logout }}>
      {children}
    </AuthContext.Provider>
  );
};

export function useAuth() {
  const ctx = useContext(AuthContext);
  if (!ctx) throw new Error('useAuth must be used within AuthProvider');
  return ctx;
}
```

### `src/lib/api.ts` (axios wrapper)

```ts
import axios from 'axios';
import { useAuth } from '../auth/AuthProvider';

const api = axios.create({
  baseURL: process.env.REACT_APP_API_ORIGIN || 'http://localhost:8080',
  withCredentials: true,
});

let isRefreshing = false;
let failedQueue: any[] = [];

const processQueue = (error: any, token: string | null = null) => {
  failedQueue.forEach(prom => {
    if (error) {
      prom.reject(error);
    } else {
      prom.resolve(token);
    }
  })
  failedQueue = [];
}

api.interceptors.response.use(
  response => response,
  async (error) => {
    const originalRequest = error.config;
    if (error.response?.status === 401 && !originalRequest._retry) {
      if (isRefreshing) {
        return new Promise(function(resolve, reject) {
          failedQueue.push({resolve, reject});
        }).then((token) => {
          originalRequest.headers['Authorization'] = 'Bearer ' + token;
          return axios(originalRequest);
        }).catch((err) => Promise.reject(err));
      }

      originalRequest._retry = true;
      isRefreshing = true;

      try {
        const rs = await axios.post('/auth/refresh', {}, { baseURL: process.env.REACT_APP_API_ORIGIN || 'http://localhost:8080', withCredentials: true });
        const newToken = rs.data.access_token;
        // update app-level auth state - this file isn't a react component so we can't call hook; instead apps should call setAccessToken via context
        processQueue(null, newToken);
        isRefreshing = false;
        originalRequest.headers['Authorization'] = 'Bearer ' + newToken;
        return axios(originalRequest);
      } catch (err) {
        processQueue(err, null);
        isRefreshing = false;
        return Promise.reject(err);
      }
    }

    return Promise.reject(error);
  }
);

export default api;
```

> Important: the axios wrapper cannot directly set React context; instead, your components should set the access token returned from login/refresh into the `AuthProvider` state (the provider tries a refresh on mount). The wrapper handles retrying API calls after a refresh.

---

## Final notes & next steps

- This example focuses on the core lifecycle and rotation. For production:
  - Use HTTPS, `Secure` cookies, proper `SameSite` settings, and set cookie domain/path correctly.
  - Make `REFRESH_TOKEN_HASH_SECRET` a real secret from a secrets manager.
  - Harden error handling and logging; don't leak whether an email exists on login.
  - Add rate-limiting and IP/device login throttling.
  - Add CSRF protections for cookie-based endpoints (double-submit cookie or origin checks).
  - Add unit/integration tests around rotation and reuse detection.
  - Consider using `JWK` and `kid` for signing/validation if you'd like external services to validate tokens easily.

If you want, I can now:

- Produce fully compile-ready Rust files with `mod` wiring and types (I tried to be complete, but I can produce exact files).
- Add SQLx migrations and `sqlx::migrate!()` bootstrap.
- Implement CSRF double-submit token flow and client code for it.

Tell me which of these you'd like next and I will generate the files.

