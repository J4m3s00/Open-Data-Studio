# GitHub Template Repository Setup

This document explains how to enable and use this repository as a GitHub template.

## For Repository Owners: Enabling GitHub Template

If you own this repository and want to enable it as a template:

### 1. Enable Template Repository on GitHub

1. Navigate to your repository on GitHub
2. Click on **Settings** (top right)
3. Scroll down to the **Template repository** section
4. Check the box **"Template repository"**
5. Save your changes

That's it! Your repository is now a template.

### 2. Add Template Badge to README (Optional)

Add this badge to the top of your README.md:

```markdown
[![Use this template](https://img.shields.io/badge/use%20this-template-blue?logo=github)](https://github.com/YOUR_USERNAME/YOUR_REPO/generate)
```

Replace `YOUR_USERNAME` and `YOUR_REPO` with your GitHub username and repository name.

### 3. Create Repository Topics

Add relevant topics to help users discover your template:

1. Go to repository Settings
2. Scroll to "Topics"
3. Add topics like:
   - `rust`
   - `react`
   - `template`
   - `actix-web`
   - `typescript`
   - `jwt-authentication`
   - `fullstack`
   - `tanstack-router`
   - `sqlx`
   - `postgresql`

### 4. Pin to Your Profile (Optional)

Pin this repository to your GitHub profile to showcase it:

1. Go to your GitHub profile
2. Click "Customize your pins"
3. Select this repository
4. Save

## For Template Users: Using This Template

### Method 1: Use Template Button (Recommended)

1. Navigate to the template repository on GitHub
2. Click the green **"Use this template"** button (top right)
3. Select **"Create a new repository"**
4. Configure your new repository:
   - Choose repository owner (personal or organization)
   - Enter repository name
   - Add description
   - Choose visibility (Public or Private)
   - **Do NOT** check "Include all branches" (only main branch is needed)
5. Click **"Create repository"**
6. Clone your new repository:
   ```bash
   git clone https://github.com/YOUR_USERNAME/YOUR_NEW_REPO.git
   cd YOUR_NEW_REPO
   ```

### Method 2: Manual Clone

If you prefer to clone manually:

```bash
# Clone the template
git clone https://github.com/TEMPLATE_OWNER/TEMPLATE_REPO.git my-project
cd my-project

# Remove template git history
rm -rf .git

# Initialize new git repository
git init
git add .
git commit -m "Initial commit from template"

# Add your remote and push
git remote add origin https://github.com/YOUR_USERNAME/YOUR_NEW_REPO.git
git branch -M main
git push -u origin main
```

### After Creating from Template

Follow these steps to customize for your project:

1. **Read SETUP.md** for detailed setup instructions
2. **Update project names:**
   - `backend/Cargo.toml`
   - `xtask/Cargo.toml`
   - `frontend/package.json`
   - `README.md`
3. **Generate JWT keys** (never use template keys in production)
4. **Update environment configuration**
5. **Customize LICENSE** with your name
6. **Remove or customize the Notes example feature**
7. **Update CLAUDE.md** with your project details

## Template Repository Best Practices

### For Maintainers

**Keep the Template Clean:**
- Remove project-specific code
- Use placeholder values for configuration
- Document all setup steps
- Provide working examples without being opinionated

**Documentation:**
- Maintain comprehensive README
- Provide SETUP guide for first-time users
- Include example features with clear documentation
- Keep CLAUDE.md updated for AI-assisted development

**Testing:**
- Test the setup process regularly
- Ensure all example features work
- Keep dependencies updated
- Test both development and production builds

**Versioning:**
- Use Git tags for template versions
- Maintain a CHANGELOG
- Document breaking changes
- Consider using release branches for major versions

### For Users

**After Creating from Template:**
- [ ] Complete all setup steps in SETUP.md
- [ ] Generate new cryptographic keys/secrets
- [ ] Update all placeholder values
- [ ] Customize branding and UI
- [ ] Remove template-specific documentation (or update it)
- [ ] Add your own documentation
- [ ] Update or remove example features
- [ ] Configure CI/CD for your project
- [ ] Setup production environment

**Don't:**
- Use template JWT keys in production
- Keep default secrets/passwords
- Leave placeholder values in production
- Skip reading the documentation
- Forget to update LICENSE with your information

## Template Features Checklist

This template includes:

- ✅ **Authentication System**
  - JWT + Refresh Token Rotation
  - Secure session management
  - Password reset functionality
  - Token reuse detection

- ✅ **Type Safety**
  - Rust → JSON Schema → Zod → TypeScript pipeline
  - Runtime validation
  - Auto-generated types

- ✅ **Example CRUD Feature**
  - Notes feature (backend + frontend)
  - Full CRUD operations
  - Type-safe API communication

- ✅ **Database**
  - PostgreSQL with SQLx
  - Migration system
  - Type-safe queries

- ✅ **Frontend**
  - React 19 with TypeScript
  - TanStack Router (file-based routing)
  - TanStack Query (server state)
  - Tailwind CSS + Radix UI
  - Auto token refresh

- ✅ **Developer Experience**
  - Hot reload on backend and frontend
  - Docker Compose for local development
  - Comprehensive documentation
  - Claude Code integration

- ✅ **Security**
  - CORS configuration
  - HttpOnly cookies
  - Password hashing (Argon2)
  - Environment-based secrets
  - Rate limiting (commented, ready to enable)

## Maintenance and Updates

### Keeping Template Updated

If you're maintaining a fork or derivative of this template:

```bash
# Add upstream remote (one time)
git remote add upstream https://github.com/ORIGINAL_OWNER/ORIGINAL_REPO.git

# Fetch upstream changes
git fetch upstream

# Merge upstream changes
git merge upstream/main

# Resolve conflicts if any
# Push updates
git push origin main
```

### Staying Updated as a User

If you want to pull updates from the template after creating your project:

```bash
# Add template as remote (one time)
git remote add template https://github.com/TEMPLATE_OWNER/TEMPLATE_REPO.git

# Fetch template updates
git fetch template

# Cherry-pick specific commits or merge carefully
git cherry-pick <commit-hash>

# Or create a branch to review changes
git checkout -b template-updates
git merge template/main
```

**Warning:** Merging template updates into an existing project can cause conflicts. Review changes carefully.

## Contributing to Template

If you want to improve this template:

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/amazing-feature`
3. Make your changes
4. Test thoroughly (setup from scratch, run all features)
5. Commit your changes: `git commit -m 'Add amazing feature'`
6. Push to the branch: `git push origin feature/amazing-feature`
7. Open a Pull Request

### Contribution Guidelines

- Maintain backward compatibility when possible
- Document all changes
- Test the complete setup process
- Update relevant documentation
- Keep the template minimal and focused
- Don't add too many opinionated choices

## Support

- **Template Issues:** Report issues with the template itself to the template repository
- **Project Issues:** Issues with your specific project should not be reported to the template repository
- **Questions:** Check documentation first, then open a discussion or issue

## License

This template is licensed under the MIT License. When you use this template:
- You can modify it freely
- You can use it for commercial projects
- You should update the LICENSE file with your information
- You're not required to credit the template (but it's appreciated!)

---

**Ready to use this template?** Click the "Use this template" button on GitHub or follow the setup instructions in SETUP.md.
