//! Organizations and organization Admins for the All-Father page. The Worker
//! enforces All-Father authority on every route. Tokens are memory only (Q-01).

use crate::users::UsersError;
use serde::{Deserialize, Serialize};
use std::time::Duration;

const API_BASE: crate::api::ApiBase = crate::api::API_BASE;

#[derive(Deserialize)]
pub struct OrgRow {
    pub id: String,
    pub name: String,
    pub is_active: bool,
}

/// Mirrors the Admin-shell form's minimum password length.
pub fn valid_admin_password(password: &str) -> bool {
    password.chars().count() >= 8
}

#[derive(Deserialize)]
pub struct AdminRow {
    pub id: String,
    pub username: String,
    #[serde(default)]
    pub email: Option<String>,
    pub is_active: bool,
}

#[derive(Serialize)]
struct NameBody<'a> {
    name: &'a str,
}

#[derive(Serialize)]
struct CreateAdminBody<'a> {
    organization_id: &'a str,
    username: &'a str,
    email: &'a str,
    password: &'a str,
}

fn client() -> Result<reqwest::Client, UsersError> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|_| UsersError::Failed)
}

fn check(status: reqwest::StatusCode) -> Result<(), UsersError> {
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

fn transport(_: reqwest::Error) -> UsersError {
    UsersError::Failed
}

pub async fn list_orgs(token: &str) -> Result<Vec<OrgRow>, UsersError> {
    let response = client()?
        .get(format!("{API_BASE}/api/allfather/organizations"))
        .bearer_auth(token)
        .send()
        .await
        .map_err(transport)?;
    check(response.status())?;
    response.json().await.map_err(|_| UsersError::Failed)
}

pub async fn create_org(token: &str, name: &str) -> Result<(), UsersError> {
    let response = client()?
        .post(format!("{API_BASE}/api/allfather/organizations"))
        .bearer_auth(token)
        .json(&NameBody { name })
        .send()
        .await
        .map_err(transport)?;
    check(response.status())
}

pub async fn rename_org(token: &str, org_id: &str, name: &str) -> Result<(), UsersError> {
    let response = client()?
        .patch(format!("{API_BASE}/api/allfather/organizations/{org_id}"))
        .bearer_auth(token)
        .json(&NameBody { name })
        .send()
        .await
        .map_err(transport)?;
    check(response.status())
}

pub async fn set_org_active(token: &str, org_id: &str, active: bool) -> Result<(), UsersError> {
    let action = if active { "activate" } else { "deactivate" };
    let response = client()?
        .post(format!(
            "{API_BASE}/api/allfather/organizations/{org_id}/{action}"
        ))
        .bearer_auth(token)
        .send()
        .await
        .map_err(transport)?;
    check(response.status())
}

pub async fn list_admins(token: &str, org_id: &str) -> Result<Vec<AdminRow>, UsersError> {
    let response = client()?
        .get(format!("{API_BASE}/api/allfather/admins"))
        .query(&[("organization_id", org_id)])
        .bearer_auth(token)
        .send()
        .await
        .map_err(transport)?;
    check(response.status())?;
    response.json().await.map_err(|_| UsersError::Failed)
}

pub async fn create_admin(
    token: &str,
    org_id: &str,
    username: &str,
    email: &str,
    password: &str,
) -> Result<(), UsersError> {
    let response = client()?
        .post(format!("{API_BASE}/api/allfather/admins"))
        .bearer_auth(token)
        .json(&CreateAdminBody {
            organization_id: org_id,
            username,
            email,
            password,
        })
        .send()
        .await
        .map_err(transport)?;
    check(response.status())
}

/// Deactivates an org Admin (DELETE) or reactivates one (POST), as the Tauri Admin does.
pub async fn set_admin_active(token: &str, admin_id: &str, active: bool) -> Result<(), UsersError> {
    let request = if active {
        client()?.post(format!(
            "{API_BASE}/api/allfather/admins/{admin_id}/reactivate"
        ))
    } else {
        client()?.delete(format!("{API_BASE}/api/admin/users/{admin_id}"))
    };
    let response = request.bearer_auth(token).send().await.map_err(transport)?;
    check(response.status())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_password_requires_eight_characters() {
        assert!(!valid_admin_password("short7"));
        assert!(valid_admin_password("longpass"));
    }

    #[test]
    fn admin_rows_accept_and_preserve_contact_email() {
        let row: AdminRow = serde_json::from_value(serde_json::json!({
            "id": "admin-1",
            "username": "admin",
            "email": "admin@example.test",
            "is_active": true
        }))
        .expect("admin row with email");
        assert_eq!(row.email.as_deref(), Some("admin@example.test"));

        let older: AdminRow = serde_json::from_value(serde_json::json!({
            "id": "admin-2",
            "username": "legacy",
            "is_active": false
        }))
        .expect("older admin row without email");
        assert_eq!(older.email, None);
    }

    #[test]
    fn status_mapping_distinguishes_forbidden_from_other_failures() {
        assert_eq!(check(reqwest::StatusCode::OK), Ok(()));
        assert_eq!(
            check(reqwest::StatusCode::FORBIDDEN),
            Err(UsersError::Forbidden)
        );
        assert_eq!(
            check(reqwest::StatusCode::BAD_REQUEST),
            Err(UsersError::Failed)
        );
    }

    #[test]
    fn create_admin_payload_matches_allfather_worker_contract() {
        let body = serde_json::to_value(CreateAdminBody {
            organization_id: "org-1",
            username: "org-admin",
            email: "admin@example.test",
            password: "temporary-secret",
        })
        .expect("serialize request");

        assert_eq!(
            body,
            serde_json::json!({
                "organization_id": "org-1",
                "username": "org-admin",
                "email": "admin@example.test",
                "password": "temporary-secret"
            })
        );
    }

    #[test]
    fn organization_name_payload_contains_only_the_name() {
        let body = serde_json::to_value(NameBody { name: "North" }).expect("serialize request");
        assert_eq!(body, serde_json::json!({ "name": "North" }));
    }
}
