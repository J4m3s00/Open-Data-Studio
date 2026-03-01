# Authentication Security Checklist

This document tracks security improvements needed for the authentication system.

## Critical (Must Fix Before Production) 🚨

### 1. ✅ Cookie Security Flags - DONE

- ✅ Add `Secure` flag (production)
- ✅ Add `SameSite` attribute
- ✅ Environment-based configuration

### 2. ✅ Rate Limiting - DONE

**Status:** DONE
**Priority:** Critical
**Files:** `backend/src/auth/rate_limit.rs`, `backend/src/api/auth/mod.rs`

- [x] Add rate limiting to login endpoint (5 attempts per minute per IP)
- [x] Add rate limiting to registration endpoint (3 attempts per minute per IP)
- [x] Add rate limiting to refresh endpoint (10 attempts per minute per IP)
- [x] Using `actix-governor` crate

**Risk:** Unlimited brute force attacks on passwords, credential stuffing, account spam.

### 3. ✅ Fix Account Enumeration - DONE

**Status:** DONE
**Priority:** Critical
**Files:** `backend/src/api/auth/login.rs:20-22`

**Current Issue:**

```rust
let Some(user) = User::find_by_email_or_username(...).await? else {
    return Ok(HttpResponse::NotFound().finish());  // ← Reveals account exists
};
```

**Problem:** Returns `404 NotFound` if user doesn't exist, allowing attackers to enumerate valid accounts.

**Fix:** Always return `401 Unauthorized "Invalid credentials"` regardless of whether user exists or password is wrong.

### 4. ✅ Session Validation on Each Request - DONE

**Status:** Done
**Priority:** Critical
**Files:** `backend/src/auth/extractor.rs`

**Current Issue:** JWT validation doesn't check if session is revoked or expired in database. A revoked session's JWT still works until expiration.

**Fix:** Query database in `AuthUser` extractor to verify session is not revoked/expired:

```rust
let session = Session::find_by_id(db, session_id).await?;
if session.revoked || session.expires_at < Utc::now() {
    return Err(Error::Unauthorized);
}
```

**Note:** This adds a database query to every authenticated request. Consider caching session revocation status in Redis if performance becomes an issue.

### 5. Input Validation

**Status:** TODO
**Priority:** Critical
**Files:** `backend/src/models/auth.rs`, `backend/src/api/auth/register.rs`

**Current Issue:** No validation on registration inputs. Can register with empty password, invalid email, single-char username.

**Fix:** Add validation rules:

- Email: valid format, max 100 chars
- Username: 3-50 chars, alphanumeric + underscore/dash only
- Password: minimum 12 chars (or 8 with complexity rules)

**Recommended:** Use `validator` crate with `#[derive(Validate)]`.

### 6. Password Requirements

**Status:** TODO
**Priority:** Critical
**Files:** `backend/src/api/auth/register.rs`, add password change endpoint

**Current Issue:** Accepts any password including "123".

**Fix:**

- [ ] Enforce minimum password strength (12+ chars recommended, or 8 with complexity)
- [ ] Consider checking against leaked password databases (Have I Been Pwned API)
- [ ] Add password strength meter in frontend

### 7. Email Verification

**Status:** TODO
**Priority:** Critical
**Files:** New migration, `backend/src/db/user.rs`, new API endpoints

**Current Issue:** Anyone can register with any email without proof of ownership.

**Implementation:**

- [ ] Add `email_verified` boolean to users table
- [ ] Add `email_verification_tokens` table (token, user_id, expires_at)
- [ ] Send verification email with token on registration
- [ ] Create `POST /auth/verify-email` endpoint
- [ ] Block unverified users from accessing protected resources (or allow with limited permissions)
- [ ] Add "resend verification email" endpoint

### 8. ✅ Password Reset Flow - DONE

**Status:** DONE
**Priority:** Critical
**Files:** `backend/migrations/20251124212748_auth.up.sql`, `backend/src/api/auth/forgot_password.rs`, `backend/src/api/auth/reset_password.rs`, `backend/src/db/password_reset.rs`, `backend/src/email.rs`

**Current Issue:** Users permanently locked out if they forget password.

**Implementation:**

- [x] Add `password_reset_tokens` table (token, user_id, expires_at, used)
- [x] Create `POST /auth/forgot-password` endpoint (accepts email, sends reset email)
- [x] Create `POST /auth/reset-password` endpoint (accepts token + new password)
- [x] Tokens expire after 1 hour
- [x] Mark token as used after successful reset
- [x] Revoke all sessions after password reset
- [x] Email sending via Gmail SMTP (configured via environment variables)

---

## Important (Should Add Soon) ⚠️

### 9. Account Lockout

**Status:** TODO
**Priority:** High
**Files:** New migration, `backend/src/api/auth/login.rs`

**Current Issue:** No protection against unlimited password guessing attempts.

**Implementation:**

- [ ] Add `failed_login_attempts` and `locked_until` to users table
- [ ] Increment counter on failed login
- [ ] Lock account for 15 minutes after 5 failed attempts
- [ ] Reset counter on successful login
- [ ] Send email notification when account is locked

### 10. Session Management Endpoints

**Status:** TODO
**Priority:** High
**Files:** New API endpoints, `backend/src/db/auth.rs`

**Current Issue:** Users can't see or revoke their active sessions.

**Implementation:**

- [ ] `GET /auth/sessions` - List active sessions with device info, IP, last used
- [ ] `DELETE /auth/sessions/:id` - Revoke specific session
- [ ] `DELETE /auth/sessions` - Logout all devices (except current)
- [ ] Add frontend UI for session management

### 11. Capture Session Metadata

**Status:** TODO
**Priority:** High
**Files:** `backend/src/api/auth/login.rs`, `register.rs`, `refresh.rs`

**Current Issue:** Database has `ip_address` and `device_info` fields but they're not populated.

**Implementation:**

- [ ] Extract IP address from request (`req.connection_info()`)
- [ ] Extract User-Agent for device fingerprinting
- [ ] Parse User-Agent to friendly device name (use `woothee` or `uap-rs` crate)
- [ ] Store on session creation
- [ ] Update `last_used_at` and IP on token refresh

### 12. Username Case Handling

**Status:** TODO
**Priority:** Medium
**Files:** `backend/src/db/user.rs`, `backend/src/api/auth/register.rs`

**Current Issue:** Database has UNIQUE constraint on username but code doesn't normalize. "User" ≠ "user" creates confusion.

**Fix:**

- [ ] Lowercase usernames on registration
- [ ] Lowercase username input on login (already lowercases email)
- [ ] Consider adding migration to lowercase existing usernames

---

## Nice to Have (Future Enhancements) 📋

### 13. CORS Origin Configuration

**Status:** TODO
**Priority:** Low
**Files:** `backend/src/main.rs:28`, `backend/src/config.rs`

**Current Issue:** CORS origin hardcoded to `http://localhost:5173`.

**Fix:** Move to config, support multiple origins for staging/production environments.

### 14. Concurrent Session Limits

**Status:** TODO
**Priority:** Low
**Files:** `backend/src/db/auth.rs`

**Current Issue:** One user could create unlimited sessions.

**Fix:**

- [ ] Add config for max sessions per user (e.g., 5)
- [ ] On new session creation, count active sessions
- [ ] If limit exceeded, revoke oldest session
- [ ] Notify user via email when session is auto-revoked

### 15. ✅ Session Cleanup Job - DONE

**Status:** DONE
**Priority:** Low
**Files:** `backend/src/scheduler.rs`, `backend/src/db/auth.rs`, `backend/src/db/password_reset.rs`, `backend/src/main.rs`

**Implementation:**

- [x] Background job to delete expired sessions (runs daily at 3:00 AM)
- [x] Clean up expired/revoked sessions
- [x] Clean up orphaned refresh token history entries
- [x] Clean up expired password reset tokens
- [x] Using `tokio-cron-scheduler` with async jobs
- [x] Scheduler initialized on server startup
- [x] Logs cleanup statistics for monitoring

### 16. Password Change Endpoint

**Status:** TODO
**Priority:** Low
**Files:** New API endpoint

**Current Issue:** Users can't change their password.

**Implementation:**

- [ ] Create `POST /auth/change-password` endpoint
- [ ] Requires old password verification
- [ ] Apply same password strength rules as registration
- [ ] Revoke all other sessions after password change
- [ ] Send email notification

### 17. Advanced Security Features

**Status:** Future
**Priority:** Low

- [ ] 2FA/TOTP support
- [ ] "New device" email notifications
- [ ] Password strength meter in frontend
- [ ] OAuth/SSO integration (Google, GitHub, etc.)
- [ ] Security keys (WebAuthn/FIDO2)
- [ ] Device trust/remember device functionality

### 18. Audit Logging

**Status:** Future
**Priority:** Low

**Implementation:**

- [ ] Create `audit_logs` table (user_id, event_type, ip_address, metadata, timestamp)
- [ ] Log security events:
  - Failed login attempts
  - Successful logins
  - Password changes
  - Password resets
  - Session revocations
  - Account lockouts
  - Email changes
- [ ] Helps with incident response and compliance (GDPR, SOC2, etc.)
- [ ] Add admin endpoint to view audit logs

---

## Recommended Implementation Order

### Phase 1: Critical Security (Do First)

1. ✅ Cookie security flags (DONE)
2. Rate limiting
3. Fix account enumeration
4. Session validation in extractor
5. Input validation

**Estimated effort:** 1-2 days

### Phase 2: Core Auth Features

6. Password requirements
7. Email verification
8. Password reset flow

**Estimated effort:** 2-3 days

### Phase 3: Enhanced Security

9. Account lockout
10. Session management UI
11. Capture session metadata
12. Username normalization

**Estimated effort:** 2-3 days

### Phase 4: Polish & Future Features

13-18. Nice-to-have features as needed

---

## Additional Security Considerations

### Database Security

- Ensure PostgreSQL is not exposed to public internet
- Use strong database passwords (not default "1234" in production)
- Consider using connection string from `_FILE` env vars for secrets management
- Enable SSL for database connections in production

### Key Management

- Keep RSA private keys (`keys/private.pem`) secure
- Never commit private keys to git (already in `.gitignore`)
- Consider using a key management service (AWS KMS, HashiCorp Vault) in production
- Rotate keys periodically

### Environment Variables

- Use strong `REFRESH_TOKEN_HASH_SECRET` in production (not "some-long-secret")
- Consider using a secrets manager for production
- Document required env vars for production deployment

### HTTPS/TLS

- Always use HTTPS in production
- Consider using a reverse proxy (nginx, Caddy) for TLS termination
- Enable HSTS headers
- Use strong TLS configuration (TLS 1.3 preferred)

### Monitoring & Alerts

- Monitor failed login rates
- Alert on unusual patterns (many failed logins, mass account creation)
- Monitor database query performance (especially after adding session validation to extractor)
- Set up error tracking (Sentry, Rollbar, etc.)

---

## Questions to Consider

1. **Session storage:** Should we move sessions to Redis for better performance? (See discussion in codebase)
2. **Token expiration:** Are 15 min access tokens and 30 day refresh tokens appropriate for your use case?
3. **Compliance:** Do you need GDPR compliance? (User data export, account deletion, consent tracking)
4. **Email provider:** What service will you use for transactional emails? (SendGrid, AWS SES, Postmark)
5. **Rate limiting strategy:** Per-IP, per-user, or both? What about users behind shared NAT/proxies?

---

## Useful Resources

- [OWASP Authentication Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Authentication_Cheat_Sheet.html)
- [OWASP Session Management Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html)
- [OWASP Password Storage Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html)
- [Have I Been Pwned API](https://haveibeenpwned.com/API/v3)
- [JWT Best Practices](https://tools.ietf.org/html/rfc8725)
