//! Staff profiles for the Admin Profiles page: list, save, import and export.
//! The Worker validates everything. Tokens are memory only (Q-01). File reads and
//! writes live here, not in the token code.

use crate::users::UsersError;
use serde::{Deserialize, Serialize};
use std::time::Duration;

const API_BASE: crate::api::ApiBase = crate::api::API_BASE;

#[derive(Deserialize, Clone)]
pub struct ProfileRow {
    pub owner_id: String,
    pub full_name: String,
    pub photo_blob_key: Option<String>,
    pub job_title: Option<String>,
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub department: Option<String>,
    pub class_label: Option<String>,
    pub parent_display_name: Option<String>,
    #[serde(default)]
    pub team_memberships: Vec<String>,
}

#[derive(Serialize)]
pub struct ProfileForm {
    pub owner_id: String,
    pub full_name: String,
    pub job_title: Option<String>,
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub department: Option<String>,
    pub photo_blob_key: Option<String>,
    pub class_label: Option<String>,
    pub parent_display_name: Option<String>,
    pub team_memberships: Vec<String>,
}

/// Mirrors the Admin-shell mandatory-field contract. The Worker remains the
/// authority; this check provides immediate field-level feedback in Slint.
pub fn validate_form(form: &ProfileForm) -> Result<(), Vec<&'static str>> {
    let mut missing = Vec::new();
    if form.owner_id.trim().is_empty() {
        missing.push("owner_id");
    }
    if form.full_name.trim().is_empty() {
        missing.push("full_name");
    }
    if form
        .job_title
        .as_deref()
        .is_none_or(|value| value.trim().is_empty())
    {
        missing.push("job_title");
    }
    if form
        .contact_email
        .as_deref()
        .is_none_or(|value| value.trim().is_empty())
    {
        missing.push("contact_email");
    }
    if form
        .contact_phone
        .as_deref()
        .is_none_or(|value| value.trim().is_empty())
    {
        missing.push("contact_phone");
    }
    if form
        .department
        .as_deref()
        .is_none_or(|value| value.trim().is_empty())
    {
        missing.push("department");
    }
    if missing.is_empty() {
        Ok(())
    } else {
        Err(missing)
    }
}

fn client() -> Result<reqwest::Client, UsersError> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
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

pub async fn list_profiles(token: &str) -> Result<Vec<ProfileRow>, UsersError> {
    let response = client()?
        .get(format!("{API_BASE}/api/profiles"))
        .bearer_auth(token)
        .send()
        .await
        .map_err(|_| UsersError::Failed)?;
    check(response.status())?;
    response.json().await.map_err(|_| UsersError::Failed)
}

pub async fn save_profile(token: &str, form: &ProfileForm) -> Result<(), UsersError> {
    let response = client()?
        .put(format!("{API_BASE}/api/admin/profiles"))
        .bearer_auth(token)
        .json(form)
        .send()
        .await
        .map_err(|_| UsersError::Failed)?;
    check(response.status())
}

/// Creation report returned by the Worker for one import batch. It is an .xlsx
/// file that contains the one-time passwords of the new accounts.
pub struct ImportReport {
    pub bytes: Vec<u8>,
    pub total: String,
    pub created: String,
    pub failed: String,
}

/// Sends the raw file as the request body. The Worker detects .xlsx by content,
/// and CSV or JSON by Content-Type. Every non-empty row creates an account.
pub async fn import_bytes(
    token: &str,
    bytes: Vec<u8>,
    content_type: &str,
) -> Result<ImportReport, UsersError> {
    let response = client()?
        .post(format!("{API_BASE}/api/admin/profiles/import"))
        .bearer_auth(token)
        .header("Content-Type", content_type)
        .body(bytes)
        .send()
        .await
        .map_err(|_| UsersError::Failed)?;
    check(response.status())?;
    let header = |name: &str| {
        response
            .headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("0")
            .to_string()
    };
    let (total, created, failed) = (
        header("x-onyx-import-total"),
        header("x-onyx-import-created"),
        header("x-onyx-import-failed"),
    );
    let bytes = response
        .bytes()
        .await
        .map(|b| b.to_vec())
        .map_err(|_| UsersError::Failed)?;
    Ok(ImportReport {
        bytes,
        total,
        created,
        failed,
    })
}

pub async fn export_bytes(token: &str, format: &str) -> Result<Vec<u8>, UsersError> {
    let response = client()?
        .get(format!("{API_BASE}/api/admin/profiles/export"))
        .query(&[("format", format)])
        .bearer_auth(token)
        .send()
        .await
        .map_err(|_| UsersError::Failed)?;
    check(response.status())?;
    response
        .bytes()
        .await
        .map(|b| b.to_vec())
        .map_err(|_| UsersError::Failed)
}

/// Opens a file picker on the calling thread. `None` means the user cancelled.
pub fn pick_import_file() -> Option<(Vec<u8>, &'static str)> {
    let path = rfd::FileDialog::new()
        .add_filter("Excel, CSV or JSON", &["xlsx", "csv", "json"])
        .pick_file()?;
    let content_type = match path.extension().and_then(|e| e.to_str()) {
        Some("json") => "application/json",
        Some("xlsx") => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        _ => "text/csv",
    };
    std::fs::read(path).ok().map(|bytes| (bytes, content_type))
}

/// Opens a save dialog and writes the bytes. `Ok(false)` means cancelled.
pub fn save_file(
    bytes: &[u8],
    file_name: &str,
    is_current: impl FnOnce() -> bool,
) -> Result<bool, UsersError> {
    let Some(path) = rfd::FileDialog::new().set_file_name(file_name).save_file() else {
        return Ok(false);
    };
    if !is_current() {
        return Ok(false);
    }
    std::fs::write(path, bytes).map_err(|_| UsersError::Failed)?;
    Ok(true)
}

/// Save a sensitive single-creation report only to a newly selected file.
/// Never overwrite an existing report or persist an unsaved report implicitly.
pub fn save_creation_report(
    bytes: &[u8],
    is_current: impl FnOnce() -> bool,
) -> Result<bool, UsersError> {
    use std::io::Write;

    let Some(path) = rfd::FileDialog::new()
        .add_filter("Excel", &["xlsx"])
        .set_file_name("onyx-creation-report.xlsx")
        .save_file()
    else {
        return Ok(false);
    };
    if !is_current() {
        return Ok(false);
    }
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&path).map_err(|_| UsersError::Failed)?;
    if file
        .write_all(bytes)
        .and_then(|()| file.sync_all())
        .is_err()
    {
        drop(file);
        let _ = std::fs::remove_file(path);
        return Err(UsersError::Failed);
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_form() -> ProfileForm {
        ProfileForm {
            owner_id: "user-1".into(),
            full_name: "Ada Lovelace".into(),
            job_title: Some("Engineer".into()),
            contact_email: Some("ada@example.test".into()),
            contact_phone: Some("+10000000000".into()),
            department: Some("Engineering".into()),
            photo_blob_key: None,
            class_label: None,
            parent_display_name: None,
            team_memberships: Vec::new(),
        }
    }

    #[test]
    fn accepts_a_complete_profile_form() {
        assert!(validate_form(&valid_form()).is_ok());
    }

    #[test]
    fn reports_every_missing_mandatory_profile_field() {
        let form = ProfileForm {
            owner_id: " ".into(),
            full_name: String::new(),
            job_title: None,
            contact_email: Some(" ".into()),
            contact_phone: None,
            department: Some(String::new()),
            photo_blob_key: None,
            class_label: None,
            parent_display_name: None,
            team_memberships: Vec::new(),
        };
        assert_eq!(
            validate_form(&form),
            Err(vec![
                "owner_id",
                "full_name",
                "job_title",
                "contact_email",
                "contact_phone",
                "department",
            ])
        );
    }
}
