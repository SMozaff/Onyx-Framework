//! Admin sign-in (Phase 1).
//!
//! The request is sent from Rust, not from the UI, with `client_type: "admin"`.
//! Tokens are kept in memory only (decision Q-01): nothing here touches disk,
//! the OS keyring, or browser storage.
//!
//! The All-Father account has the reserved id `__allfather__`, which is not a
//! UUID. The id is accepted as an opaque string on purpose.

use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Canonical ONYX API base shared by the native Admin and web clients.
const API_BASE: crate::api::ApiBase = crate::api::API_BASE;
const LOGIN_TIMEOUT: Duration = Duration::from_secs(30);
const LOGOUT_TIMEOUT: Duration = Duration::from_secs(5);
const REFRESH_SKEW: Duration = Duration::from_secs(30);
const KNOWN_ROLES: [&str; 3] = ["ALL_FATHER", "ORGANIZATION_ADMIN", "STAFF"];

#[derive(Serialize)]
struct LoginRequest<'a> {
    username: &'a str,
    password: &'a str,
    client_type: &'static str,
}

#[derive(Deserialize)]
struct LoginWire {
    access_token: String,
    refresh_token: String,
    expires_in: u64,
    user: UserWire,
}

#[derive(Deserialize)]
struct UserWire {
    id: String,
    username: String,
    organization_id: String,
    is_admin: bool,
    class: Option<String>,
    role: String,
}

/// A signed-in Admin session. Holds tokens in memory for the life of the
/// process. Deliberately has no `Debug` or `Clone`, so tokens cannot end up
/// in logs or copies.
pub struct AdminSession {
    pub user_id: String,
    pub username: String,
    pub organization_id: String,
    pub role: String,
    pub is_admin: bool,
    access_token: String,
    refresh_token: String,
    expires_at: Instant,
}

impl AdminSession {
    pub fn is_authorized(&self) -> bool {
        self.is_admin && matches!(self.role.as_str(), "ALL_FATHER" | "ORGANIZATION_ADMIN")
    }

    fn same_identity(&self, other: &Self) -> bool {
        self.user_id == other.user_id
            && self.username == other.username
            && self.organization_id == other.organization_id
            && self.role == other.role
            && self.is_admin == other.is_admin
    }
}

/// Failure kinds for the UI. Never carries the response body or tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginError {
    InvalidCredentials,
    Timeout,
    Network,
    Server { status: u16 },
    InvalidResponse,
}

/// Parses a successful login body into a session. Pure, so it can be tested
/// without a network.
pub fn session_from_body(body: &str) -> Result<AdminSession, LoginError> {
    let wire: LoginWire = serde_json::from_str(body).map_err(|_| LoginError::InvalidResponse)?;
    if wire.access_token.is_empty() || wire.refresh_token.is_empty() || wire.expires_in == 0 {
        return Err(LoginError::InvalidResponse);
    }
    let expires_at = Instant::now()
        .checked_add(Duration::from_secs(wire.expires_in))
        .ok_or(LoginError::InvalidResponse)?;
    let user = wire.user;
    if user.id.is_empty()
        || user.username.is_empty()
        || user.organization_id.is_empty()
        || !KNOWN_ROLES.contains(&user.role.as_str())
    {
        return Err(LoginError::InvalidResponse);
    }
    let _ = user.class; // accepted as null or string; not shown in Phase 1
    Ok(AdminSession {
        user_id: user.id,
        username: user.username,
        organization_id: user.organization_id,
        role: user.role,
        is_admin: user.is_admin,
        access_token: wire.access_token,
        refresh_token: wire.refresh_token,
        expires_at,
    })
}

/// Sends `POST /api/auth/login` as the Admin client.
pub async fn sign_in(
    username: &str,
    password: &str,
    request_id: &str,
) -> Result<AdminSession, LoginError> {
    let client = reqwest::Client::builder()
        .timeout(LOGIN_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| LoginError::Network)?;
    let response = client
        .post(format!("{API_BASE}/api/auth/login"))
        .header("X-ONYX-Request-ID", request_id)
        .json(&LoginRequest {
            username,
            password,
            client_type: "admin",
        })
        .send()
        .await
        .map_err(|error| {
            if error.is_timeout() {
                LoginError::Timeout
            } else {
                LoginError::Network
            }
        })?;

    let status = response.status();
    if status == reqwest::StatusCode::UNAUTHORIZED {
        return Err(LoginError::InvalidCredentials);
    }
    if !status.is_success() {
        return Err(LoginError::Server {
            status: status.as_u16(),
        });
    }
    let body = response
        .text()
        .await
        .map_err(|_| LoginError::InvalidResponse)?;
    session_from_body(&body)
}

/// Rotation returns any discarded sessions for best-effort server revocation.
/// Tokens remain in Rust memory; no token or response body reaches the UI.
#[derive(Default)]
struct TokenResolution {
    token: Option<String>,
    revoke: Vec<AdminSession>,
}

#[derive(Default)]
struct AuthorityState {
    generation: u64,
    session: Option<AdminSession>,
}

/// Shared Admin authority across all request threads. The async mutex
/// serializes refreshes even though each caller owns its own Tokio runtime.
/// The synchronous lock is never held across a network await.
#[derive(Default)]
pub struct SessionAuthority {
    state: Mutex<AuthorityState>,
    rotation: tokio::sync::Mutex<()>,
}

impl SessionAuthority {
    pub fn begin_login(&self) -> Option<u64> {
        let mut state = self.state.lock().ok()?;
        if state.session.is_some() {
            return None;
        }
        state.generation = state.generation.wrapping_add(1);
        Some(state.generation)
    }

    // `AdminSession` is returned on failure so the caller can revoke it
    // without cloning (it is deliberately not `Clone`). That makes the `Err`
    // variant larger than clippy's 128-byte threshold, but install runs once
    // per sign-in on an error path only; boxing it would add an allocation to
    // buy nothing. Same reasoning as the documented crate-level allow in
    // `api-server`.
    #[allow(clippy::result_large_err)]
    pub fn install(&self, generation: u64, session: AdminSession) -> Result<(), AdminSession> {
        let Ok(mut state) = self.state.lock() else {
            return Err(session);
        };
        if state.generation != generation || state.session.is_some() || !session.is_authorized() {
            return Err(session);
        }
        state.session = Some(session);
        Ok(())
    }

    pub fn is_current(&self, generation: u64) -> bool {
        self.state
            .lock()
            .is_ok_and(|state| state.generation == generation)
    }

    pub fn active_generation(&self) -> Option<u64> {
        let state = self.state.lock().ok()?;
        state.session.as_ref().map(|_| state.generation)
    }

    pub fn is_active(&self, generation: u64) -> bool {
        self.active_generation() == Some(generation)
    }

    pub fn organization_id(&self) -> Option<String> {
        self.state
            .lock()
            .ok()?
            .session
            .as_ref()
            .map(|session| session.organization_id.clone())
    }

    /// Drop local authority immediately; stale callbacks cannot install or use
    /// credentials from this generation after a subsequent login or logout.
    pub fn end_session(&self) -> Option<(u64, Option<AdminSession>)> {
        let mut state = self.state.lock().ok()?;
        state.generation = state.generation.wrapping_add(1);
        Some((state.generation, state.session.take()))
    }

    fn invalidate(&self, generation: u64) -> Option<AdminSession> {
        let mut state = self.state.lock().ok()?;
        if state.generation != generation {
            return None;
        }
        state.session.take()
    }

    pub fn invalidate_and_revoke(&self, generation: u64) {
        if let Some(old) = self.invalidate(generation) {
            revoke_in_background(old);
        }
    }

    pub async fn access_token(&self, generation: u64) -> Option<String> {
        let resolution = self
            .resolve_token_with(
                generation,
                |token| async move { refresh_session(&token).await },
            )
            .await;
        for session in resolution.revoke {
            revoke_in_background(session);
        }
        resolution.token
    }

    async fn resolve_token_with<F, Fut>(&self, generation: u64, refresh: F) -> TokenResolution
    where
        F: FnOnce(String) -> Fut,
        Fut: std::future::Future<Output = Result<AdminSession, LoginError>>,
    {
        let _rotation = self.rotation.lock().await;
        let refresh_token = {
            let Ok(state) = self.state.lock() else {
                return TokenResolution::default();
            };
            let Some(session) = state.session.as_ref() else {
                return TokenResolution::default();
            };
            if state.generation != generation {
                return TokenResolution::default();
            }
            if session.expires_at > Instant::now() + REFRESH_SKEW {
                return TokenResolution {
                    token: Some(session.access_token.clone()),
                    revoke: Vec::new(),
                };
            }
            session.refresh_token.clone()
        };

        // The Worker consumes the refresh token once. Do not retry a failed
        // or uncertain rotation; Admin must sign in again.
        let result = refresh(refresh_token).await;
        let Ok(mut state) = self.state.lock() else {
            return TokenResolution {
                token: None,
                revoke: result.into_iter().collect(),
            };
        };
        let still_current = state.generation == generation && state.session.is_some();
        match result {
            Ok(rotated)
                if still_current
                    && rotated.is_authorized()
                    && rotated.expires_at > Instant::now()
                    && state
                        .session
                        .as_ref()
                        .is_some_and(|current| current.same_identity(&rotated)) =>
            {
                let token = rotated.access_token.clone();
                state.session = Some(rotated);
                TokenResolution {
                    token: Some(token),
                    revoke: Vec::new(),
                }
            }
            other => {
                let mut revoke: Vec<AdminSession> = other.into_iter().collect();
                if still_current {
                    revoke.extend(state.session.take());
                }
                TokenResolution {
                    token: None,
                    revoke,
                }
            }
        }
    }
}

async fn refresh_session(refresh_token: &str) -> Result<AdminSession, LoginError> {
    let client = reqwest::Client::builder()
        .timeout(LOGIN_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| LoginError::Network)?;
    let response = client
        .post(format!("{API_BASE}/api/auth/refresh"))
        .json(&serde_json::json!({ "refresh_token": refresh_token }))
        .send()
        .await
        .map_err(|_| LoginError::Network)?;
    if !response.status().is_success() {
        return Err(LoginError::Server {
            status: response.status().as_u16(),
        });
    }
    let body = response
        .text()
        .await
        .map_err(|_| LoginError::InvalidResponse)?;
    session_from_body(&body)
}

/// Explicit logout revokes the Worker session family. A network failure must
/// not restore local authority or be represented as confirmed server logout.
async fn revoke(session: &AdminSession) -> bool {
    let Ok(client) = reqwest::Client::builder()
        .timeout(LOGOUT_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
    else {
        return false;
    };
    let Ok(response) = client
        .post(format!("{API_BASE}/api/auth/logout"))
        .bearer_auth(&session.access_token)
        .json(&serde_json::json!({ "refresh_token": &session.refresh_token }))
        .send()
        .await
    else {
        return false;
    };
    if !response.status().is_success() {
        return false;
    }
    response
        .json::<serde_json::Value>()
        .await
        .is_ok_and(|body| body.get("success").and_then(serde_json::Value::as_bool) == Some(true))
}

pub fn revoke_blocking(session: &AdminSession) -> bool {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .is_ok_and(|rt| rt.block_on(revoke(session)))
}

pub fn revoke_in_background(session: AdminSession) {
    std::thread::spawn(move || {
        let _ = revoke_blocking(&session);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALLFATHER_BODY: &str = r#"{
        "access_token": "test-access",
        "refresh_token": "test-refresh",
        "expires_in": 900,
        "user": {
            "id": "__allfather__",
            "username": "fanoos",
            "organization_id": "__allfather__",
            "is_admin": true,
            "class": null,
            "role": "ALL_FATHER"
        }
    }"#;

    #[test]
    fn accepts_allfather_reserved_id_without_uuid_parsing() {
        let session = session_from_body(ALLFATHER_BODY).expect("valid session");
        assert_eq!(session.user_id, "__allfather__");
        assert_eq!(session.username, "fanoos");
        assert_eq!(session.role, "ALL_FATHER");
        assert!(session.is_admin);
    }

    #[test]
    fn preserves_non_admin_status_for_the_ui_entry_gate() {
        let body = ALLFATHER_BODY.replace("\"is_admin\": true", "\"is_admin\": false");
        let session = session_from_body(&body).expect("valid non-admin session");
        assert!(!session.is_admin);
    }

    #[test]
    fn rejects_unknown_role() {
        let body = ALLFATHER_BODY.replace("ALL_FATHER", "GUEST");
        assert_eq!(
            session_from_body(&body).err(),
            Some(LoginError::InvalidResponse)
        );
    }

    #[test]
    fn rejects_empty_tokens() {
        let body = ALLFATHER_BODY.replace("test-refresh", "");
        assert_eq!(
            session_from_body(&body).err(),
            Some(LoginError::InvalidResponse)
        );
    }

    #[test]
    fn rejects_malformed_body() {
        assert_eq!(
            session_from_body("not json").err(),
            Some(LoginError::InvalidResponse)
        );
    }

    #[test]
    fn request_declares_admin_client() {
        let body = serde_json::to_value(LoginRequest {
            username: "fanoos",
            password: "x",
            client_type: "admin",
        })
        .expect("serialize");
        assert_eq!(body["client_type"], "admin");
    }

    fn active_session(authority: &SessionAuthority, expires_soon: bool) -> u64 {
        let mut session = session_from_body(ALLFATHER_BODY).expect("valid session");
        if expires_soon {
            session.expires_at = Instant::now();
        }
        let generation = authority.begin_login().expect("login generation");
        assert!(authority.install(generation, session).is_ok());
        generation
    }

    #[test]
    fn rejects_zero_or_missing_expiry() {
        let zero = ALLFATHER_BODY.replace("\"expires_in\": 900", "\"expires_in\": 0");
        let missing = ALLFATHER_BODY.replace("\"expires_in\": 900,", "");
        assert!(session_from_body(&zero).is_err());
        assert!(session_from_body(&missing).is_err());
    }

    #[test]
    fn logout_invalidates_generation_and_rejects_stale_login() {
        let authority = SessionAuthority::default();
        let generation = authority.begin_login().expect("login generation");
        let (_, discarded) = authority.end_session().expect("logout");
        assert!(discarded.is_none());
        let stale = session_from_body(ALLFATHER_BODY).expect("valid session");
        assert!(authority.install(generation, stale).is_err());
        assert!(!authority.is_current(generation));
        assert!(authority.active_generation().is_none());
    }

    #[test]
    fn ordinary_staff_cannot_install_admin_authority() {
        let authority = SessionAuthority::default();
        let generation = authority.begin_login().expect("login generation");
        let staff = ALLFATHER_BODY.replace("ALL_FATHER", "STAFF");
        let session = session_from_body(&staff).expect("valid wire response");
        assert!(authority.install(generation, session).is_err());
        assert!(authority.active_generation().is_none());
    }

    #[tokio::test]
    async fn valid_access_token_does_not_rotate() {
        let authority = SessionAuthority::default();
        let generation = active_session(&authority, false);
        let outcome = authority
            .resolve_token_with(generation, |_| async { panic!("unexpected refresh") })
            .await;
        assert_eq!(outcome.token.as_deref(), Some("test-access"));
        assert!(outcome.revoke.is_empty());
    }

    #[tokio::test]
    async fn concurrent_callers_rotate_only_once() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let authority = SessionAuthority::default();
        let generation = active_session(&authority, true);
        let calls = AtomicUsize::new(0);
        let first = authority.resolve_token_with(generation, |_| async {
            calls.fetch_add(1, Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(10)).await;
            session_from_body(&ALLFATHER_BODY.replace("test-access", "rotated-access"))
        });
        let second = authority.resolve_token_with(generation, |_| async {
            calls.fetch_add(1, Ordering::SeqCst);
            session_from_body(&ALLFATHER_BODY.replace("test-access", "rotated-access"))
        });
        let (first, second) = tokio::join!(first, second);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(first.token.as_deref(), Some("rotated-access"));
        assert_eq!(second.token.as_deref(), Some("rotated-access"));
    }

    #[tokio::test]
    async fn refresh_failure_drops_authority() {
        for failure in [
            LoginError::Network,
            LoginError::Timeout,
            LoginError::Server { status: 401 },
            LoginError::Server { status: 503 },
        ] {
            let authority = SessionAuthority::default();
            let generation = active_session(&authority, true);
            let outcome = authority
                .resolve_token_with(generation, |_| async { Err(failure) })
                .await;
            assert!(outcome.token.is_none());
            assert_eq!(outcome.revoke.len(), 1);
            assert!(!authority.is_active(generation));
        }
    }

    #[tokio::test]
    async fn logout_during_rotation_cannot_restore_authority() {
        let authority = SessionAuthority::default();
        let generation = active_session(&authority, true);
        let outcome = authority
            .resolve_token_with(generation, |_| async {
                let (_, old) = authority.end_session().expect("logout");
                assert!(old.is_some());
                session_from_body(ALLFATHER_BODY)
            })
            .await;
        assert!(outcome.token.is_none());
        assert_eq!(outcome.revoke.len(), 1);
        assert!(authority.active_generation().is_none());
        assert!(!authority.is_current(generation));
    }

    #[tokio::test]
    async fn changed_identity_on_refresh_is_rejected() {
        let authority = SessionAuthority::default();
        let generation = active_session(&authority, true);
        let outcome = authority
            .resolve_token_with(generation, |_| async {
                session_from_body(&ALLFATHER_BODY.replace("fanoos", "changed"))
            })
            .await;
        assert!(outcome.token.is_none());
        assert_eq!(outcome.revoke.len(), 2);
        assert!(!authority.is_active(generation));
    }

    /// Guard for decision Q-01: the Admin sign-in code must not write tokens
    /// to disk, the OS keyring, or browser storage.
    #[test]
    fn token_code_has_no_persistent_storage() {
        let sources = [include_str!("auth.rs"), include_str!("main.rs")];
        let forbidden = [
            concat!("std::", "fs"),
            concat!("keyr", "ing"),
            concat!("session", "Storage"),
            concat!("local", "Storage"),
            concat!("File", "::create"),
        ];
        for source in sources {
            // Code only: comments may name these things.
            let code: String = source
                .lines()
                .filter(|line| !line.trim_start().starts_with("//"))
                .collect::<Vec<_>>()
                .join("\n");
            for pattern in forbidden {
                assert!(!code.contains(pattern), "forbidden storage use: {pattern}");
            }
        }
    }
}
