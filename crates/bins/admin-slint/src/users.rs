//! Users for the Admin Users page. Every call goes through the Worker, which is
//! the authorization boundary. Tokens come from memory only (Q-01).

use serde::{Deserialize, Serialize};
use std::time::Duration;

const API_BASE: crate::api::ApiBase = crate::api::API_BASE;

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
    Unauthorized,
    Forbidden,
    FeatureUnavailable,
    Failed,
    /// The Worker rejected a command because a concurrency value was missing or stale.
    Conflict(ConcurrencyCode),
}

#[derive(Serialize)]
struct CreateUserBody<'a> {
    first_name: &'a str,
    last_name: &'a str,
    national_id: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    contact_email: Option<&'a str>,
    class: Option<&'a str>,
}

/// A successful account creation must be distinguished from delivery of its
/// one-time-password workbook. Never retry a creation automatically.
pub enum StaffCreation {
    Report(Vec<u8>),
    CreatedWithoutReport,
    Uncertain,
}

const XLSX_MIME: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

fn is_creation_workbook(content_type: &str, bytes: &[u8]) -> bool {
    content_type
        .split(';')
        .next()
        .is_some_and(|kind| kind.trim() == XLSX_MIME)
        && bytes.starts_with(b"PK\x03\x04")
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
    if status == reqwest::StatusCode::UNAUTHORIZED {
        Err(UsersError::Unauthorized)
    } else if status == reqwest::StatusCode::FORBIDDEN {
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
    let response = crate::policy::check(response).await?;
    response
        .json::<Vec<UserRow>>()
        .await
        .map_err(|_| UsersError::Failed)
}

pub async fn create_user(
    access_token: &str,
    first_name: &str,
    last_name: &str,
    national_id: &str,
    contact_email: Option<&str>,
    class: Option<&str>,
) -> Result<StaffCreation, UsersError> {
    let response = client()?
        .post(format!("{API_BASE}/api/admin/users"))
        .bearer_auth(access_token)
        .json(&CreateUserBody {
            first_name,
            last_name,
            national_id,
            contact_email,
            class,
        })
        .send()
        .await;
    let Ok(response) = response else {
        return Ok(StaffCreation::Uncertain);
    };
    let status = response.status();
    if status != reqwest::StatusCode::CREATED {
        if status == reqwest::StatusCode::NOT_IMPLEMENTED {
            let body = response.text().await.unwrap_or_default();
            return match crate::policy::classify_error(status, &body) {
                UsersError::FeatureUnavailable => Err(UsersError::FeatureUnavailable),
                _ => Ok(StaffCreation::Uncertain),
            };
        }
        if status.is_server_error()
            || status.is_success()
            || status == reqwest::StatusCode::REQUEST_TIMEOUT
        {
            return Ok(StaffCreation::Uncertain);
        }
        map_status(status)?;
        return Ok(StaffCreation::Uncertain);
    }
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    match response.bytes().await {
        Ok(bytes) if is_creation_workbook(&content_type, &bytes) => {
            Ok(StaffCreation::Report(bytes.to_vec()))
        }
        _ => Ok(StaffCreation::CreatedWithoutReport),
    }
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
    crate::policy::check(response).await.map(|_| ())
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
    crate::policy::check(response).await.map(|_| ())
}

pub async fn set_active(access_token: &str, user_id: &str, active: bool) -> Result<(), UsersError> {
    let action = if active { "activate" } else { "deactivate" };
    let response = client()?
        .post(format!("{API_BASE}/api/admin/users/{user_id}/{action}"))
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|_| UsersError::Failed)?;
    crate::policy::check(response).await.map(|_| ())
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
            map_status(reqwest::StatusCode::UNAUTHORIZED),
            Err(UsersError::Unauthorized)
        );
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
            first_name: "Ada",
            last_name: "Lovelace",
            national_id: "0000000000",
            contact_email: Some("operator@example.test"),
            class: Some("staff"),
        })
        .expect("serialize request");

        assert_eq!(
            body,
            serde_json::json!({
                "first_name": "Ada",
                "last_name": "Lovelace",
                "national_id": "0000000000",
                "contact_email": "operator@example.test",
                "class": "staff"
            })
        );
        assert!(body.get("username").is_none());
        assert!(body.get("password").is_none());
    }

    #[test]
    fn optional_contact_email_is_omitted() {
        let body = serde_json::to_value(CreateUserBody {
            first_name: "Ada",
            last_name: "Lovelace",
            national_id: "0000000000",
            contact_email: None,
            class: None,
        })
        .expect("serialize request");
        assert!(body.get("contact_email").is_none());
        assert!(body["class"].is_null());
    }

    #[test]
    fn creation_report_requires_xlsx_content_type_and_zip_signature() {
        assert!(is_creation_workbook(XLSX_MIME, b"PK\x03\x04data"));
        assert!(!is_creation_workbook("application/json", b"PK\x03\x04data"));
        assert!(!is_creation_workbook(XLSX_MIME, b"not a workbook"));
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
