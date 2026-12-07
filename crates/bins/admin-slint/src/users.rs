//! Users for the Admin Users page. Every call goes through the Worker, which is
//! the authorization boundary. Tokens come from memory only (Q-01).

use serde::{Deserialize, Serialize};
use std::time::Duration;

const API_BASE: &str = "https://onyx-framework.soheil-mozaffari.workers.dev";

#[derive(Deserialize, Clone)]
pub struct UserRow {
    pub id: String,
    pub username: String,
    pub is_admin: bool,
    pub class: Option<String>,
    pub parent_user_id: Option<String>,
    pub is_active: bool,
}

/// Stable Worker concurrency identifiers (owner decision 2026-11-15). The UI maps
/// these identifiers to text; it never infers a cause from the error text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConcurrencyCode {
    LifecycleEpochRequired,
    AuthorityEpochRequired,
    EpochMismatch,
    VersionConflict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsersError {
    Forbidden,
    Failed,
    /// The Worker rejected a command because a concurrency value was missing or stale.
    Conflict(ConcurrencyCode),
}

#[derive(Serialize)]
struct CreateUserBody<'a> {
    username: &'a str,
    email: &'a str,
    password: &'a str,
    class: Option<&'a str>,
}

#[derive(Serialize)]
struct ClassBody<'a> {
    class: Option<&'a str>,
}

#[derive(Serialize)]
struct ParentBody<'a> {
    parent_user_id: Option<&'a str>,
}

fn client() -> Result<reqwest::Client, UsersError> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|_| UsersError::Failed)
}

fn map_status(status: reqwest::StatusCode) -> Result<(), UsersError> {
    if status == reqwest::StatusCode::FORBIDDEN {
        Err(UsersError::Forbidden)
    } else if status.is_success() {
        Ok(())
    } else {
        Err(UsersError::Failed)
    }
}

/// Human-readable parent option that still carries the UUID needed by the Worker.
pub fn parent_display_label(username: &str, id: &str) -> String {
    format!("{username} · {id}")
}

/// Extracts the UUID suffix from a displayed parent option. Empty clears the
/// assignment; malformed labels are rejected rather than sent.
pub fn parent_id_from_display(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    value
        .rsplit_once(" · ")
        .map(|(_, id)| id.trim().to_string())
        .filter(|id| !id.is_empty())
}

pub async fn list_users(access_token: &str) -> Result<Vec<UserRow>, UsersError> {
    let response = client()?
        .get(format!("{API_BASE}/api/admin/users"))
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|_| UsersError::Failed)?;
    map_status(response.status())?;
    response
        .json::<Vec<UserRow>>()
        .await
        .map_err(|_| UsersError::Failed)
}

pub async fn create_user(
    access_token: &str,
    username: &str,
    email: &str,
    password: &str,
    class: Option<&str>,
) -> Result<(), UsersError> {
    let response = client()?
        .post(format!("{API_BASE}/api/admin/users"))
        .bearer_auth(access_token)
        .json(&CreateUserBody {
            username,
            email,
            password,
            class,
        })
        .send()
        .await
        .map_err(|_| UsersError::Failed)?;
    map_status(response.status())
}

pub async fn set_class(
    access_token: &str,
    user_id: &str,
    class: Option<&str>,
) -> Result<(), UsersError> {
    let response = client()?
        .post(format!("{API_BASE}/api/admin/users/{user_id}/class"))
        .bearer_auth(access_token)
        .json(&ClassBody { class })
        .send()
        .await
        .map_err(|_| UsersError::Failed)?;
    map_status(response.status())
}

pub async fn set_parent(
    access_token: &str,
    user_id: &str,
    parent_id: Option<&str>,
) -> Result<(), UsersError> {
    let response = client()?
        .post(format!("{API_BASE}/api/admin/users/{user_id}/parent"))
        .bearer_auth(access_token)
        .json(&ParentBody {
            parent_user_id: parent_id,
        })
        .send()
        .await
        .map_err(|_| UsersError::Failed)?;
    map_status(response.status())
}

pub async fn set_active(access_token: &str, user_id: &str, active: bool) -> Result<(), UsersError> {
    let action = if active { "activate" } else { "deactivate" };
    let response = client()?
        .post(format!("{API_BASE}/api/admin/users/{user_id}/{action}"))
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|_| UsersError::Failed)?;
    map_status(response.status())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parent_labels_round_trip_without_exposing_raw_ids_in_the_picker() {
        let label = parent_display_label("Ada", "user-uuid");
        assert_eq!(label, "Ada · user-uuid");
        assert_eq!(parent_id_from_display(&label).as_deref(), Some("user-uuid"));
        assert_eq!(parent_id_from_display(""), None);
        assert_eq!(parent_id_from_display("invalid"), None);
    }

    #[test]
    fn status_mapping_distinguishes_forbidden_from_other_failures() {
        assert_eq!(map_status(reqwest::StatusCode::OK), Ok(()));
        assert_eq!(
            map_status(reqwest::StatusCode::FORBIDDEN),
            Err(UsersError::Forbidden)
        );
        assert_eq!(
            map_status(reqwest::StatusCode::BAD_REQUEST),
            Err(UsersError::Failed)
        );
        assert_eq!(
            map_status(reqwest::StatusCode::INTERNAL_SERVER_ERROR),
            Err(UsersError::Failed)
        );
    }

    #[test]
    fn create_user_payload_preserves_worker_contract() {
        let body = serde_json::to_value(CreateUserBody {
            username: "operator",
            email: "operator@example.test",
            password: "temporary-secret",
            class: Some("staff"),
        })
        .expect("serialize request");

        assert_eq!(
            body,
            serde_json::json!({
                "username": "operator",
                "email": "operator@example.test",
                "password": "temporary-secret",
                "class": "staff"
            })
        );
    }

    #[test]
    fn parent_and_class_payloads_keep_nullable_fields_explicit() {
        let class = serde_json::to_value(ClassBody { class: None }).expect("serialize class");
        let parent = serde_json::to_value(ParentBody {
            parent_user_id: None,
        })
        .expect("serialize parent");

        assert_eq!(class, serde_json::json!({ "class": null }));
        assert_eq!(parent, serde_json::json!({ "parent_user_id": null }));
    }
}
