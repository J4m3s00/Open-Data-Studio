# Setup & Initialization Guide

This guide walks you through setting up and customizing the Rust + React template for your project.

## Prerequisites

Before you begin, make sure you have installed:

- **Rust** 1.70+ ([Install via rustup](https://rustup.rs/))
- **Node.js** 18+ and npm ([Install](https://nodejs.org/))
- **Docker** and **Docker Compose** ([Install](https://docs.docker.com/get-docker/))
- **OpenSSL** (for generating JWT keys)

Verify installations:
```bash
rust --version    # Should show 1.70 or higher
node --version    # Should show v18 or higher
docker --version  # Should show Docker version
```

## Step-by-Step Setup

### 1. Get the Template

**Option A: Use as GitHub Template** (Recommended)
1. Click "Use this template" button on GitHub
2. Create your new repository
3. Clone your new repository:
   ```bash
   git clone https://github.com/YOUR_USERNAME/YOUR_PROJECT.git
   cd YOUR_PROJECT
   ```

**Option B: Clone Directly**
```bash
git clone https://github.com/YOUR_USERNAME/ruct.git my-project
cd my-project
rm -rf .git
git init
git add .
git commit -m "Initial commit from template"
```

### 2. Customize Project Names

Update project names in the following files:

**backend/Cargo.toml:**
```toml
[package]
name = "your-project-name"  # Change from "backend"
version = "0.1.0"
```

**xtask/Cargo.toml:**
```toml
[package]
name = "your-project-xtask"  # Keep "xtask" suffix
```

**frontend/package.json:**
```json
{
  "name": "your-project-frontend",
  "description": "Your project description"
}
```

**README.md:**
- Update the title
- Replace example URLs
- Add your project-specific information

### 3. Setup Database

**Start PostgreSQL with Docker Compose:**
```bash
docker compose -f compose.dev.yaml up -d
```

This starts PostgreSQL with default credentials:
- Host: `localhost:5432`
- Database: `database`
- User: `postgres`
- Password: `1234`

**Customize database (optional):**

Edit `compose.dev.yaml` to change database name, user, or password:
```yaml
services:
  postgres:
    environment:
      POSTGRES_USER: your_user
      POSTGRES_PASSWORD: your_password
      POSTGRES_DB: your_database
```

**Run migrations:**
```bash
cd backend
sqlx migrate run
cd ..
```

Expected output:
```
Applied 20251124212748/migrate auth
Applied 20260113180917/migrate create notes table
```

### 4. Generate JWT Keys

Generate RSA key pair for JWT signing:

```bash
mkdir -p keys
openssl genrsa -out keys/private.pem 2048
openssl rsa -in keys/private.pem -pubout -out keys/public.pem
```

For production, use 4096-bit keys:
```bash
openssl genrsa -out keys/private.pem 4096
openssl rsa -in keys/private.pem -pubout -out keys/public.pem
```

**Security Note:** Never commit these keys to git. They're already in `.gitignore`.

### 5. Configure Environment Variables

Create `.env` file in project root (optional, defaults work for local dev):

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
JWT_ISSUER=https://auth.example.com       # Change to your domain
JWT_AUDIENCE=my-api                       # Change to your API identifier
ACCESS_TOKEN_TTL_MIN=15
REFRESH_TOKEN_TTL_DAYS=30

# Security - CHANGE IN PRODUCTION!
REFRESH_TOKEN_HASH_SECRET=some-long-secret-change-in-production
COOKIE_DOMAIN=localhost

# CORS
FRONTEND_ORIGIN=http://localhost:5173
```

**Important Security Settings for Production:**
- Generate cryptographically random `REFRESH_TOKEN_HASH_SECRET`: `openssl rand -base64 32`
- Update `JWT_ISSUER` and `JWT_AUDIENCE` to match your domain
- Set `COOKIE_DOMAIN` to your production domain
- Update `FRONTEND_ORIGIN` to your production frontend URL

### 6. Install Dependencies

**Backend:**
```bash
# Rust dependencies are auto-installed during build
cargo build
```

**Frontend:**
```bash
npm install --prefix frontend
```

### 7. Generate Type Schemas

Generate JSON schemas from Rust types and Zod schemas for TypeScript:

```bash
npm run gen
```

This runs:
1. `cargo xtask gen` - Generates JSON schemas from Rust models
2. `npm --prefix frontend run gen:zod` - Generates Zod schemas from JSON

Expected output in `schemas/` directory:
- `Auth.json`
- `Notes.json`

Expected output in `frontend/src/generated/`:
- `Auth.ts`
- `Notes.ts`

### 8. Start Development Servers

**Terminal 1 - Backend:**
```bash
cargo run --bin backend
```

Expected output:
```
Server running on http://0.0.0.0:3000
```

**Terminal 2 - Frontend:**
```bash
npm --prefix frontend run dev
```

Expected output:
```
  VITE v5.x.x  ready in xxx ms

  ➜  Local:   http://localhost:5173/
```

### 9. Test the Application

1. Open http://localhost:5173 in your browser
2. Click "Register" and create an account
3. Login with your credentials
4. Navigate to "Notes" to test the example CRUD feature
5. Create, edit, and delete some notes

## Customization Checklist

After setup, customize the template for your project:

### Essential Customizations

- [ ] Update project names in `Cargo.toml` and `package.json`
- [ ] Generate production-grade JWT keys (4096-bit)
- [ ] Change `REFRESH_TOKEN_HASH_SECRET` to a cryptographically random value
- [ ] Update `JWT_ISSUER` and `JWT_AUDIENCE`
- [ ] Update README.md with your project information
- [ ] Add a LICENSE file (see next section)
- [ ] Update `CLAUDE.md` if using Claude Code

### Branding & UI

- [ ] Update `frontend/index.html` metadata (title, description, favicon)
- [ ] Customize `frontend/src/routes/__root.tsx` layout
- [ ] Add your logo and branding assets
- [ ] Configure Tailwind theme in `frontend/tailwind.config.js`
- [ ] Update colors, fonts, and styling

### Features

- [ ] Review and customize the Notes example (or remove it)
- [ ] Add your domain-specific features
- [ ] Update database migrations as needed
- [ ] Add new API endpoints following the patterns
- [ ] Create frontend routes for your features

### Security

- [ ] Review and complete `AUTH_SECURITY_TODO.md` checklist
- [ ] Setup rate limiting (currently commented out in auth routes)
- [ ] Configure password policies if needed
- [ ] Setup email service for password resets
- [ ] Add additional security headers
- [ ] Configure HTTPS for production

## Adding a LICENSE

Choose a license for your project:

**MIT License** (Permissive):
```bash
curl -o LICENSE https://opensource.org/licenses/MIT
# Edit LICENSE to add your name and year
```

**Apache 2.0** (Permissive with patent grant):
```bash
curl -o LICENSE https://www.apache.org/licenses/LICENSE-2.0.txt
```

**GPL-3.0** (Copyleft):
```bash
curl -o LICENSE https://www.gnu.org/licenses/gpl-3.0.txt
```

Update `README.md` to reflect your chosen license.

## Next Steps

Now that your template is set up:

1. **Read the documentation:**
   - `README.md` - Overview and quick reference
   - `CLAUDE.md` - Detailed architecture and development guide
   - `actix_auth_example.md` - Authentication implementation details
   - `AUTH_SECURITY_TODO.md` - Security checklist

2. **Explore the example features:**
   - Authentication flow (register, login, logout)
   - Notes CRUD operations
   - Type-safe API communication

3. **Start building:**
   - Plan your features
   - Create database migrations
   - Define models with schema generation
   - Build API endpoints
   - Create frontend routes

4. **Setup production environment:**
   - Deploy PostgreSQL database
   - Setup environment variables securely
   - Configure HTTPS
   - Deploy backend and frontend
   - Setup monitoring and logging

## Troubleshooting

### Database Connection Issues

**Error: "error connecting to database"**
```bash
# Check if PostgreSQL is running
docker ps | grep postgres

# Restart PostgreSQL
docker compose -f compose.dev.yaml restart

# Check logs
docker compose -f compose.dev.yaml logs postgres
```

### Migration Errors

**Error: "migration already applied"**
```bash
# List applied migrations
cd backend
sqlx migrate info

# Rollback last migration
sqlx migrate revert
```

### Schema Generation Issues

**Error: "failed to generate schemas"**
```bash
# Clean and rebuild
cargo clean
npm run gen
```

### Port Already in Use

**Error: "Address already in use"**
```bash
# Find process using port 3000
lsof -i :3000
# or
netstat -an | grep 3000

# Kill the process
kill -9 <PID>
```

### TypeScript/Zod Errors

**Error: "Cannot find module '@/generated/...'"**
```bash
# Regenerate schemas
npm run gen

# Check generated files exist
ls frontend/src/generated/
```

## Getting Help

- Check existing issues: [GitHub Issues](https://github.com/YOUR_USERNAME/YOUR_PROJECT/issues)
- Review documentation in the project root
- For template-specific questions, refer to the original template repository

## Contributing

If you find issues with the template or have suggestions:
1. Fork the repository
2. Create a feature branch
3. Submit a pull request with your improvements

---

**Happy Building!** You're now ready to develop your full-stack Rust + React application.
