//! Mobile-access policy for the Admin Settings page. The Worker validates the
//! classes and the expected version, and rejects stale saves. Memory-only tokens (Q-01).

use crate::users::UsersError;
use serde::{Deserialize, Serialize};
use std::time::Duration;

const API_BASE: crate::api::ApiBase = crate::api::API_BASE;

#[derive(Deserialize, Clone)]
pub struct MobileAccess {
    pub allowed_classes: Vec<String>,
    pub version: i64,
    pub enforcement_status: String,
}

impl MobileAccess {
    fn validate(&mut self) -> Result<(), UsersError> {
        const CLASSES: [&str; 5] = [
            "top_level_manager",
            "senior_manager",
            "team_leader",
            "supervisor",
            "staff",
        ];
        if self.version < 0 || self.version > i64::from(i32::MAX) {
            return Err(UsersError::Failed);
        }
        // Match the Tauri Admin projection: ignore unknown classes rather than
        // making an otherwise readable policy unavailable.
        self.allowed_classes
            .retain(|class| CLASSES.contains(&class.as_str()));
        Ok(())
    }
}

#[derive(Serialize)]
struct SaveBody<'a> {
    allowed_classes: &'a [String],
    expected_version: i64,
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

pub async fn get_mobile_access(token: &str) -> Result<MobileAccess, UsersError> {
    let response = client()?
        .get(format!("{API_BASE}/api/admin/mobile-access"))
        .bearer_auth(token)
        .send()
        .await
        .map_err(|_| UsersError::Failed)?;
    check(response.status())?;
    let mut policy: MobileAccess = response.json().await.map_err(|_| UsersError::Failed)?;
    policy.validate()?;
    Ok(policy)
}

pub async fn put_mobile_access(
    token: &str,
    allowed_classes: &[String],
    expected_version: i64,
) -> Result<MobileAccess, UsersError> {
    let response = client()?
        .put(format!("{API_BASE}/api/admin/mobile-access"))
        .bearer_auth(token)
        .json(&SaveBody {
            allowed_classes,
            expected_version,
        })
        .send()
        .await
        .map_err(|_| UsersError::Failed)?;
    check(response.status())?;
    let mut policy: MobileAccess = response.json().await.map_err(|_| UsersError::Failed)?;
    policy.validate()?;
    Ok(policy)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_policy() -> MobileAccess {
        MobileAccess {
            allowed_classes: vec!["staff".into(), "team_leader".into()],
            version: 3,
            enforcement_status: "enabled_server_policy".into(),
        }
    }

    #[test]
    fn accepts_a_valid_mobile_access_projection() {
        assert!(valid_policy().validate().is_ok());
    }

    #[test]
    fn filters_unknown_classes_and_preserves_future_enforcement_labels() {
        let mut policy = valid_policy();
        policy.allowed_classes.push("superuser".into());
        policy.enforcement_status = "future_server_policy_mode".into();
        assert!(policy.validate().is_ok());
        assert_eq!(
            policy.allowed_classes,
            vec!["staff".to_string(), "team_leader".to_string()]
        );
        assert_eq!(policy.enforcement_status, "future_server_policy_mode");
    }

    #[test]
    fn rejects_negative_or_out_of_range_versions() {
        let mut policy = valid_policy();
        policy.version = -1;
        assert!(policy.validate().is_err());

        let mut policy = valid_policy();
        policy.version = i64::from(i32::MAX) + 1;
        assert!(policy.validate().is_err());
    }
}
