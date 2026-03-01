# Rust + React Full-Stack Template

A production-ready full-stack web application template featuring **Rust (Actix-web)** backend with **React 19 + TypeScript** frontend, complete with secure JWT authentication and end-to-end type safety.

[![Use this template](https://img.shields.io/badge/use%20this-template-blue?logo=github)](https://github.com/J4m3s00/rust-react-fullstack-template/generate)

> **Repository Owners:** See [TEMPLATE.md](./TEMPLATE.md) for instructions on enabling this as a GitHub template repository.

## Features

### Security & Authentication

- **JWT + Refresh Token Rotation**: Secure authentication with RS256-signed access tokens (15 min TTL) and rotating refresh tokens
- **Token Reuse Detection**: Automatically revokes entire session families on token theft attempts
- **HttpOnly Cookies**: Refresh tokens stored securely in HttpOnly cookies
- **CORS Configured**: Proper cross-origin setup for API-frontend communication

### Type Safety Pipeline

- **Rust → JSON Schema → Zod → TypeScript**: Automatic type generation from backend to frontend
- **End-to-End Validation**: Runtime validation with Zod schemas generated from Rust types
- **Single Source of Truth**: Define types once in Rust, use everywhere

### Backend (Rust + Actix-web)

- **PostgreSQL** with SQLx for type-safe database queries
- **RS256 JWT** signing with public/private key pairs
- **Session Management** with refresh token rotation and audit trail
- **Environment-based Config** with support for Docker secrets (`*_FILE` env vars)
- **Connection Pooling** with retry logic
- **Modular Architecture** with clean separation of concerns

### Frontend (React 19 + TypeScript)

- **TanStack Router** for type-safe, file-based routing
- **TanStack Query** for server state management
- **Axios** with automatic token refresh on 401 responses
- **Radix UI** primitives with **Tailwind CSS** styling (shadcn/ui compatible)
- **Vite** for fast development and optimized builds

### Developer Experience

- **Hot Module Replacement** on both frontend and backend
- **Database Migrations** with SQLx
- **Docker Compose** for local PostgreSQL
- **Auto-generated Route Trees** with TanStack Router
- **ESLint + TypeScript** for code quality

## Tech Stack

| Layer           | Technology                        |
| --------------- | --------------------------------- |
| **Backend**     | Rust, Actix-web, SQLx, PostgreSQL |
| **Frontend**    | React 19, TypeScript, Vite        |
| **Routing**     | TanStack Router (file-based)      |
| **State**       | TanStack Query                    |
| **Styling**     | Tailwind CSS, Radix UI            |
| **Auth**        | JWT (RS256), Refresh Tokens       |
| **Type Safety** | Schemars → JSON Schema → Zod      |

## Quick Start

### Prerequisites

- **Rust** (1.70+) - [Install](https://rustup.rs/)
- **Node.js** (18+) - [Install](https://nodejs.org/)
- **Docker** & **Docker Compose** - [Install](https://docs.docker.com/get-docker/)
- **PostgreSQL** (or use Docker Compose)

### 1. Clone the Template

If using as a GitHub template:

```bash
# Click "Use this template" on GitHub, then clone your new repo
git clone https://github.com/YOUR_USERNAME/YOUR_PROJECT.git
cd YOUR_PROJECT
```

Or clone directly:

```bash
git clone https://github.com/YOUR_USERNAME/ruct.git my-project
cd my-project
rm -rf .git
git init
```

### 2. Setup Database

```bash
# Start PostgreSQL via Docker
docker compose -f compose.dev.yaml up -d

# Run migrations (from backend directory)
cd backend && sqlx migrate run && cd ..
```

### 3. Generate JWT Keys

```bash
mkdir -p keys
openssl genrsa -out keys/private.pem 2048
openssl rsa -in keys/private.pem -pubout -out keys/public.pem
```

### 4. Install Dependencies

```bash
# Backend dependencies are managed by Cargo (auto-installed on build)

# Frontend dependencies
npm install --prefix frontend
```

### 5. Generate Type Schemas

```bash
# Generate JSON schemas from Rust types AND Zod schemas for TypeScript
npm run gen
```

### 6. Start Development Servers

```bash
# Terminal 1 - Backend (http://localhost:3000)
cargo run --bin backend

# Terminal 2 - Frontend (http://localhost:5173)
npm --prefix frontend run dev
```

### 7. Test the Application

Open http://localhost:5173 in your browser. You should see the landing page with login/register options.

- **Register** a new account at `/register`
- **Login** at `/login`
- Access protected routes (if implemented)

## Project Structure

```
.
├── backend/                 # Rust backend (Actix-web)
│   ├── src/
│   │   ├── api/            # HTTP handlers
│   │   │   └── auth/       # Authentication endpoints
│   │   ├── auth/           # JWT & auth utilities
│   │   ├── db/             # Database layer
│   │   ├── models/         # Request/response types (→ JSON schemas)
│   │   ├── config.rs       # Environment configuration
│   │   ├── error.rs        # Custom error types
│   │   └── main.rs         # Server entry point
│   ├── migrations/         # SQLx database migrations
│   └── Cargo.toml
│
├── frontend/               # React frontend (TypeScript)
│   ├── src/
│   │   ├── routes/         # TanStack Router pages
│   │   ├── components/     # Reusable UI components
│   │   ├── lib/           # Utilities (API client, etc.)
│   │   ├── generated/     # Auto-generated Zod schemas
│   │   └── main.tsx       # App entry point
│   └── package.json
│
├── xtask/                 # Build tool for schema generation
│   └── src/main.rs        # Rust → JSON schema generator
│
├── schemas/               # Generated JSON schemas (committed)
│   ├── LoginRequest.json
│   ├── RegisterRequest.json
│   └── TokenResponse.json
│
├── keys/                  # JWT signing keys (gitignored)
│   ├── private.pem
│   └── public.pem
│
├── CLAUDE.md              # AI assistant instructions
├── actix_auth_example.md  # Detailed auth implementation guide
└── compose.dev.yaml       # Docker Compose for PostgreSQL
```

## Environment Variables

Create a `.env` file in the project root (optional, defaults work for local dev):

```bash
# Server
SERVER_PORT=3000

# Database
POSTGRES_HOST=localhost
POSTGRES_PORT=5432
POSTGRES_USER=postgres
POSTGRES_PASSWORD=1234
POSTGRES_DB=database

# JWT Configuration
JWT_PRIVATE_KEY_PEM_PATH=./keys/private.pem
JWT_PUBLIC_KEY_PEM_PATH=./keys/public.pem
JWT_ISSUER=https://auth.example.com
JWT_AUDIENCE=my-api
ACCESS_TOKEN_TTL_MIN=15
REFRESH_TOKEN_TTL_DAYS=30

# Security
REFRESH_TOKEN_HASH_SECRET=some-long-secret-change-in-production
COOKIE_DOMAIN=localhost

# CORS
FRONTEND_ORIGIN=http://localhost:5173
```

**Docker Secrets Support**: All env vars support `*_FILE` suffix (e.g., `POSTGRES_PASSWORD_FILE=/run/secrets/db_password`)

## Common Tasks

### Adding New API Types

1. Define struct in `backend/src/models/*.rs`:

```rust
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, JsonSchema)]
pub struct MyRequest {
    pub name: String,
    pub value: i32,
}
```

2. Register in `xtask/src/main.rs`:

```rust
schemas! {
    "backend/src/models/auth.rs": {
        LoginRequest,
        RegisterRequest,
        TokenResponse,
        MyRequest,  // Add here
    }
}
```

3. Generate schemas:

```bash
npm run gen
```

4. Use in frontend:

```typescript
import { MyRequestSchema } from "@/generated/MyRequest";

// Runtime validation
const data = MyRequestSchema.parse(userInput);
```

### Creating Database Migrations

```bash
cd backend
sqlx migrate add my_migration_name
# Edit the generated .up.sql and .down.sql files
sqlx migrate run
```

### Adding Authenticated Endpoints

1. Create handler in `backend/src/api/`:

```rust
use crate::auth::jwt::validate_token;

async fn protected_handler(req: HttpRequest) -> Result<HttpResponse> {
    let claims = validate_token(&req)?;
    // Use claims.sub for user_id
    Ok(HttpResponse::Ok().json("Protected data"))
}
```

2. Register route in `mod.rs`

Frontend automatically handles auth via `lib/api.ts` - just make requests with the `api` instance.

## Authentication Flow

This template implements a secure, production-ready authentication system:

1. **Registration/Login**: User provides credentials → server returns access token (JWT) + refresh token (opaque, HttpOnly cookie)
2. **API Requests**: Frontend sends access token in `Authorization: Bearer <token>` header
3. **Token Expiry**: When access token expires (15 min), API returns 401
4. **Auto-Refresh**: Frontend automatically calls `/auth/refresh` with refresh token cookie, gets new tokens, retries original request
5. **Token Rotation**: Each refresh generates a new refresh token, old one is marked as used
6. **Security**: If a used refresh token is reused, entire session family is revoked (prevents token theft)

See `actix_auth_example.md` for detailed implementation guide.

## Customization

### 1. Update Project Name

- [ ] Replace "ruct" with your project name in `backend/Cargo.toml` and `xtask/Cargo.toml`
- [ ] Update `frontend/package.json` name and description
- [ ] Update database name in `.env` or `compose.dev.yaml`
- [ ] Update `CLAUDE.md` project overview

### 2. Configure JWT

- [ ] Generate production-grade RSA keys (4096-bit for production)
- [ ] Update `JWT_ISSUER` and `JWT_AUDIENCE` to match your domain
- [ ] Change `REFRESH_TOKEN_HASH_SECRET` to a cryptographically random value
- [ ] Adjust token TTLs for your security requirements

### 3. Customize Frontend

- [ ] Update `frontend/src/routes/__root.tsx` for your layout
- [ ] Add your logo and branding
- [ ] Configure Tailwind theme in `frontend/tailwind.config.js`
- [ ] Update `frontend/index.html` metadata

### 4. Setup Production Environment

- [ ] Use environment variables or Docker secrets for sensitive config
- [ ] Setup HTTPS with valid TLS certificates
- [ ] Configure CORS for your production domain
- [ ] Setup database backups
- [ ] Configure logging and monitoring

## Example Features

This template includes authentication out of the box. To see a full CRUD example, check the `/examples` branch (coming soon) or follow these patterns:

### Backend CRUD Example

```rust
// In backend/src/api/tasks.rs
pub async fn create_task(
    pool: web::Data<PgPool>,
    req: web::Json<CreateTaskRequest>,
) -> Result<HttpResponse> {
    let task = sqlx::query_as!(
        Task,
        "INSERT INTO tasks (title, user_id) VALUES ($1, $2) RETURNING *",
        req.title,
        req.user_id
    )
    .fetch_one(pool.get_ref())
    .await?;

    Ok(HttpResponse::Created().json(task))
}
```

### Frontend Query Example

```typescript
// In frontend/src/routes/tasks/index.tsx
import { useQuery } from '@tanstack/react-query'
import { api } from '@/lib/api'

export default function TasksPage() {
  const { data: tasks } = useQuery({
    queryKey: ['tasks'],
    queryFn: () => api.get('/tasks').then(res => res.data)
  })

  return <div>{/* Render tasks */}</div>
}
```

## Documentation

This template includes comprehensive documentation to help you get started and develop effectively:

- **[SETUP.md](./SETUP.md)** - **Start here!** Complete setup and initialization guide for new projects
- **[TEMPLATE.md](./TEMPLATE.md)** - Instructions for repository owners to enable GitHub template feature
- **[CLAUDE.md](./CLAUDE.md)** - Detailed project structure and development guide (optimized for Claude Code)
- **[actix_auth_example.md](./actix_auth_example.md)** - Complete authentication implementation walkthrough
- **[AUTH_SECURITY_TODO.md](./AUTH_SECURITY_TODO.md)** - Security checklist and TODOs for production readiness

## Testing

```bash
# Backend tests
cargo test

# Frontend tests (configure as needed)
npm --prefix frontend run test
```

## Building for Production

```bash
# Backend
cargo build --release --bin backend

# Frontend
npm --prefix frontend run build
# Output in frontend/dist/
```

## Contributing

This is a template repository - feel free to fork and customize for your needs!

If you find bugs or have suggestions:

1. Fork the repository
2. Create a feature branch
3. Submit a pull request

## License

[MIT](./LICENSE) - See LICENSE file for details

## Acknowledgments

- Built with [Actix-web](https://actix.rs/)
- Frontend powered by [React](https://react.dev/) and [Vite](https://vitejs.dev/)
- Routing by [TanStack Router](https://tanstack.com/router)
- UI components inspired by [shadcn/ui](https://ui.shadcn.com/)

---

**Ready to build?** Start by customizing the authentication flows and adding your first feature! Check out [CLAUDE.md](./CLAUDE.md) for development workflows and architecture details.
