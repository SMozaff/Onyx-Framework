//! Native Slint bridge to ONYX's shared client composition.
//!
//! This adapter delegates to the shared client-composition registries, event bus,
//! sync agent and file coordinator. It does not create a parallel command model
//! or expose session bearer tokens to the UI.

use std::{path::Path, sync::Arc};

use client_composition::{
    event_bus::{EventFilter, Subscription},
    query_registry::QueryEnvelope,
    sync_agent::SyncStatus,
};
use platform_contracts::CommandEnvelope;
use platform_kernel::{ActorContext, ObjectId};
use sha2::{Digest, Sha256};

use crate::composition::SlintComposition;
use desktop_session::session_authority::{SessionGeneration, SessionSummary};

const MAX_FILE_SIZE_BYTES: u64 = 100 * 1024 * 1024;

fn ensure_file_size(size: u64) -> Result<(), String> {
    if size > MAX_FILE_SIZE_BYTES {
        Err("file exceeds the 100 MiB upload limit".to_string())
    } else {
        Ok(())
    }
}

fn ensure_content_hash_matches(content: &[u8], expected_hash: &str) -> Result<(), String> {
    let mut hasher = Sha256::new();
    hasher.update(content);
    let actual_hash = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    if actual_hash != expected_hash {
        return Err("downloaded file content does not match its recorded SHA-256 hash".to_string());
    }
    Ok(())
}

fn validate_file_download_access(
    aggregate: &serde_json::Value,
    user_id: ObjectId,
    content_hash: &str,
) -> Result<(), String> {
    let status = aggregate
        .get("status")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "file asset status is missing".to_string())?;
    if status != "Active" {
        return Err("file is not available for download in its current state".to_string());
    }

    let access = aggregate
        .get("access")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| "file asset access list is missing".to_string())?;
    let user_id = serde_json::to_value(user_id).map_err(|error| error.to_string())?;
    if !access.contains(&user_id) {
        return Err("the active user is not authorized to download this file".to_string());
    }

    let versions = aggregate
        .get("versions")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| "file asset versions are missing".to_string())?;
    if !versions.iter().any(|version| {
        version
            .get("content_hash")
            .and_then(serde_json::Value::as_str)
            == Some(content_hash)
    }) {
        return Err("content hash is not a recorded version of this file asset".to_string());
    }
    Ok(())
}

/// Writes a completed download without ever replacing an existing destination.
/// A same-directory hard link is the atomic no-clobber step; if the filesystem
/// does not support it, the operation fails closed rather than falling back to
/// an overwriting rename.
async fn write_download_without_overwrite(
    destination: &Path,
    content: &[u8],
) -> Result<(), String> {
    use tokio::io::AsyncWriteExt;

    let file_name = destination
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("download");
    let temporary =
        destination.with_file_name(format!(".{file_name}.onyx-{}.tmp", uuid::Uuid::new_v4()));

    let write_result = async {
        let mut file = tokio::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .await
            .map_err(|error| {
                format!(
                    "creating temporary download {}: {error}",
                    temporary.display()
                )
            })?;
        file.write_all(content).await.map_err(|error| {
            format!(
                "writing temporary download {}: {error}",
                temporary.display()
            )
        })?;
        file.sync_all().await.map_err(|error| {
            format!(
                "syncing temporary download {}: {error}",
                temporary.display()
            )
        })?;
        Ok::<(), String>(())
    }
    .await;

    if let Err(error) = write_result {
        let _ = tokio::fs::remove_file(&temporary).await;
        return Err(error);
    }

    if let Err(error) = tokio::fs::hard_link(&temporary, destination).await {
        let _ = tokio::fs::remove_file(&temporary).await;
        if error.kind() == std::io::ErrorKind::AlreadyExists {
            return Err(
                "destination already exists; choose a new path to avoid overwriting data"
                    .to_string(),
            );
        }
        return Err(format!(
            "creating destination {} without overwriting existing data: {error}",
            destination.display()
        ));
    }

    let _ = tokio::fs::remove_file(&temporary).await;
    Ok(())
}

async fn ensure_aggregate_belongs_to_organization(
    state: &client_composition::app_state::AppState,
    target_id: ObjectId,
    organization_id: ObjectId,
) -> Result<(), String> {
    let stored_organization =
        sqlx::query_scalar::<_, Vec<u8>>("SELECT organization_id FROM aggregates WHERE id = ?")
            .bind(target_id.0.to_vec())
            .fetch_optional(&state.pool)
            .await
            .map_err(|error| format!("checking aggregate organization: {error}"))?;

    if stored_organization.is_some_and(|stored| stored != organization_id.0.to_vec()) {
        return Err("aggregate belongs to a different organization".to_string());
    }
    Ok(())
}

/// Validates target scope for tenant/user-scoped list queries before dispatch.
/// Returns `true` when `query_type` is one of the approved list queries, or
/// `false` when the caller must perform the aggregate-organization lookup.
fn validate_list_query_target(
    query_type: &str,
    target_id: ObjectId,
    summary: &SessionSummary,
) -> Result<bool, String> {
    match query_type {
        "ListNotifications" => {
            if target_id != summary.user_id {
                return Err(
                    "ListNotifications is restricted to the active session user".to_string(),
                );
            }
            Ok(true)
        }
        "ListMissions" | "ListTasks" | "ListConversations" | "ListMessages" => {
            if target_id != summary.organization_id {
                return Err(format!(
                    "{query_type} is restricted to the active session organization"
                ));
            }
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// Thin, session-bound bridge from native Slint screens to client-composition.
#[derive(Clone)]
pub struct DesktopCommandQueryAdapter {
    composition: Arc<SlintComposition>,
}

impl DesktopCommandQueryAdapter {
    /// Creates an adapter over the desktop process's single composition root.
    pub fn new(composition: Arc<SlintComposition>) -> Self {
        Self { composition }
    }

    async fn session(&self) -> Result<SessionSummary, String> {
        let summary = self
            .composition
            .current_summary()
            .await
            .ok_or_else(|| "an authenticated desktop session is required".to_string())?;
        if summary.must_change_password {
            return Err("password change is required before local operations".to_string());
        }
        Ok(summary)
    }

    async fn session_guard(&self) -> Result<(SessionSummary, SessionGeneration), String> {
        let summary = self.session().await?;
        let generation = self
            .composition
            .session
            .current_generation()
            .await
            .ok_or_else(|| {
                "the desktop session changed while starting the operation".to_string()
            })?;
        Ok((summary, generation))
    }

    async fn ensure_current(&self, generation: SessionGeneration) -> Result<(), String> {
        if self
            .composition
            .session
            .is_generation_current(generation)
            .await
        {
            Ok(())
        } else {
            Err("the desktop session changed while the operation was running".to_string())
        }
    }

    async fn app_state(&self) -> Result<Arc<client_composition::app_state::AppState>, String> {
        self.session().await?;
        self.composition
            .active_app_state()
            .await
            .ok_or_else(|| "the organization application runtime is not initialized".to_string())
    }

    fn validate_command_actor(
        envelope: &CommandEnvelope<serde_json::Value>,
        summary: &desktop_session::session_authority::SessionSummary,
        expected_device: ObjectId,
    ) -> Result<(), String> {
        if envelope.actor.user_id != summary.user_id
            || envelope.actor.organization_id != summary.organization_id
            || envelope.actor.device_id != expected_device
            || envelope.target.organization_id != summary.organization_id
        {
            return Err(
                "command actor, device, and target organization must match the active session"
                    .to_string(),
            );
        }
        Ok(())
    }

    /// Dispatches a canonical command envelope through AppState's CommandRegistry.
    ///
    /// The actor identity and target tenant are checked against the live session
    /// before the shared registry is invoked. Domain authorization remains in
    /// the registered domain handlers and hierarchy authority.
    pub async fn execute_command(
        &self,
        envelope: CommandEnvelope<serde_json::Value>,
    ) -> Result<serde_json::Value, String> {
        let (summary, generation) = self.session_guard().await?;
        Self::validate_command_actor(&envelope, &summary, self.composition.device_id())?;
        let state = self.app_state().await?;
        ensure_aggregate_belongs_to_organization(
            &state,
            envelope.target.id,
            summary.organization_id,
        )
        .await?;
        let result = state
            .command_registry
            .dispatch(envelope)
            .await
            .map_err(|error| error.to_string())?;
        self.ensure_current(generation).await?;
        Ok(result)
    }

    /// Executes one registered aggregate query through AppState's QueryRegistry.
    pub async fn execute_query(
        &self,
        query_type: impl Into<String>,
        target_id: ObjectId,
    ) -> Result<serde_json::Value, String> {
        let (summary, generation) = self.session_guard().await?;
        let state = self.app_state().await?;
        let query_type = query_type.into();
        if !validate_list_query_target(&query_type, target_id, &summary)? {
            ensure_aggregate_belongs_to_organization(&state, target_id, summary.organization_id)
                .await?;
        }
        let result = state
            .query_registry
            .dispatch(QueryEnvelope {
                query_type,
                target_id,
            })
            .await
            .map_err(|error| error.to_string())?;
        self.ensure_current(generation).await?;
        Ok(result)
    }

    /// Subscribes to events for the authenticated organization only.
    ///
    /// Dropping the returned subscription ends the receiver. Its bus is owned by
    /// the current organization AppState and is closed when that state is torn down.
    pub async fn subscribe_events(&self) -> Result<Subscription, String> {
        let summary = self.session().await?;
        let state = self.app_state().await?;
        Ok(state.event_bus.subscribe(EventFilter {
            organization_id: summary.organization_id,
            event_types: None,
        }))
    }

    /// Returns the current SyncAgent status snapshot for the active organization.
    pub async fn get_sync_status(&self) -> Result<SyncStatus, String> {
        let state = self.app_state().await?;
        Ok(state.sync_agent.status().await)
    }

    /// Uploads a local file through the existing multi-step file coordinator.
    /// The actor is derived from the session; UI-supplied identity is not accepted.
    pub async fn upload_file(
        &self,
        path: impl AsRef<Path>,
    ) -> Result<client_composition::file_upload::UploadOutcome, String> {
        let (summary, generation) = self.session_guard().await?;
        let state = self.app_state().await?;
        let path = path.as_ref();
        use tokio::io::AsyncReadExt;

        let file = tokio::fs::File::open(path)
            .await
            .map_err(|error| format!("opening {}: {error}", path.display()))?;
        let metadata = file
            .metadata()
            .await
            .map_err(|error| format!("reading metadata for {}: {error}", path.display()))?;
        ensure_file_size(metadata.len())?;
        let mut limited_reader = file.take(MAX_FILE_SIZE_BYTES + 1);
        let mut content = Vec::with_capacity(metadata.len().min(MAX_FILE_SIZE_BYTES) as usize);
        limited_reader
            .read_to_end(&mut content)
            .await
            .map_err(|error| format!("reading {}: {error}", path.display()))?;
        self.ensure_current(generation).await?;
        ensure_file_size(content.len() as u64)?;
        let file_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("untitled")
            .to_string();
        let actor = ActorContext {
            user_id: summary.user_id,
            device_id: self.composition.device_id(),
            organization_id: summary.organization_id,
        };
        let result = state
            .file_upload_coordinator
            .upload_new_file(
                actor,
                file_name,
                "application/octet-stream".to_string(),
                &content,
            )
            .await
            .map_err(|error| error.to_string())?;
        self.ensure_current(generation).await?;
        Ok(result)
    }

    /// Downloads a content-addressed file into a native filesystem destination.
    pub async fn download_file(
        &self,
        file_asset_id: ObjectId,
        content_hash: &str,
        destination_path: impl AsRef<Path>,
    ) -> Result<u64, String> {
        let (summary, generation) = self.session_guard().await?;
        let file_asset = self.execute_query("GetFileAsset", file_asset_id).await?;
        let aggregate = file_asset
            .get("aggregate")
            .ok_or_else(|| "file asset query returned no aggregate".to_string())?;
        validate_file_download_access(aggregate, summary.user_id, content_hash)?;

        let state = self.app_state().await?;
        let content = state
            .file_upload_coordinator
            .download(content_hash)
            .await
            .map_err(|error| error.to_string())?
            .ok_or_else(|| format!("no stored content for hash {content_hash}"))?;
        self.ensure_current(generation).await?;
        ensure_file_size(content.len() as u64)?;
        ensure_content_hash_matches(&content, content_hash)?;
        let destination = destination_path.as_ref();
        self.ensure_current(generation).await?;
        write_download_without_overwrite(destination, &content).await?;
        self.ensure_current(generation).await?;
        Ok(content.len() as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use desktop_session::session_authority::SessionSummary;
    use platform_kernel::OrganizationId;

    #[test]
    fn upload_size_limit_accepts_exactly_100_mib_and_rejects_larger_files() {
        assert!(ensure_file_size(MAX_FILE_SIZE_BYTES).is_ok());
        assert!(ensure_file_size(MAX_FILE_SIZE_BYTES + 1).is_err());
    }

    #[test]
    fn download_hash_is_verified_before_writing() {
        assert!(ensure_content_hash_matches(
            b"abc",
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        )
        .is_ok());
        assert!(ensure_content_hash_matches(b"abc", "00").is_err());
    }

    #[test]
    fn file_download_requires_active_asset_grant_and_recorded_version() {
        let user_id = ObjectId([1; 16]);
        let other_user = ObjectId([9; 16]);
        let active_asset = serde_json::json!({
            "status": "Active",
            "access": [user_id],
            "versions": [{"content_hash": "abc123", "size_bytes": 6}]
        });
        assert!(validate_file_download_access(&active_asset, user_id, "abc123").is_ok());
        assert!(validate_file_download_access(&active_asset, other_user, "abc123").is_err());
        assert!(validate_file_download_access(&active_asset, user_id, "not-a-version").is_err());

        let quarantined = serde_json::json!({
            "status": "Quarantined",
            "access": [user_id],
            "versions": [{"content_hash": "abc123", "size_bytes": 6}]
        });
        assert!(validate_file_download_access(&quarantined, user_id, "abc123").is_err());
    }

    #[tokio::test]
    async fn download_finalization_never_overwrites_an_existing_file() {
        let dir = tempfile::tempdir().expect("temporary directory");
        let destination = dir.path().join("existing.txt");
        tokio::fs::write(&destination, b"keep original")
            .await
            .expect("write existing file");

        let error = write_download_without_overwrite(&destination, b"new content")
            .await
            .expect_err("existing destination must be preserved");
        assert!(error.contains("already exists"));
        assert_eq!(
            tokio::fs::read(&destination).await.unwrap(),
            b"keep original"
        );

        let new_destination = dir.path().join("new.txt");
        write_download_without_overwrite(&new_destination, b"new content")
            .await
            .expect("write new destination");
        assert_eq!(
            tokio::fs::read(&new_destination).await.unwrap(),
            b"new content"
        );
    }

    fn summary() -> SessionSummary {
        SessionSummary {
            server_address: "https://org.example".to_string(),
            user_id: ObjectId([1; 16]),
            organization_id: ObjectId([2; 16]),
            username: "staff".to_string(),
            is_admin: false,
            must_change_password: false,
        }
    }

    fn envelope(
        user_id: ObjectId,
        organization_id: OrganizationId,
        device_id: ObjectId,
        target_organization_id: OrganizationId,
    ) -> CommandEnvelope<serde_json::Value> {
        use platform_kernel::{
            ActorContext, AuthorityEpoch, AuthorityProof, AuthorityScope, CommandId, CorrelationId,
            DomainObjectRef, LifecycleEpoch, ObjectVersion, OperationId, ProofType, SchemaVersion,
            Timestamp, VectorClock,
        };
        CommandEnvelope {
            command_id: CommandId::new_random(),
            operation_id: OperationId::new_random(),
            command_type: "NoSuchCommand".to_string(),
            schema_version: SchemaVersion::new("1.0.0"),
            target: DomainObjectRef {
                id: ObjectId::new_random(),
                r#type: "mission".to_string(),
                organization_id: target_organization_id,
            },
            expected_version: ObjectVersion::INITIAL,
            expected_lifecycle_epoch: LifecycleEpoch::INITIAL,
            expected_authority_epoch: AuthorityEpoch::INITIAL,
            actor: ActorContext {
                user_id,
                device_id,
                organization_id,
            },
            authority_proof: AuthorityProof {
                proof_type: ProofType::Jwt,
                scope: AuthorityScope {
                    organization_id,
                    object_type: "mission".to_string(),
                    object_id: None,
                    command_types: vec!["NoSuchCommand".to_string()],
                    delegation_depth: 0,
                },
                issued_at: Timestamp::from_nanos(0),
                expires_at: Timestamp::from_nanos(1),
                signature: None,
            },
            issued_at: Timestamp::from_nanos(0),
            vector_clock: VectorClock::new(),
            correlation_id: CorrelationId::new_random(),
            causation_id: None,
            payload: serde_json::json!({}),
        }
    }

    #[test]
    fn command_actor_must_match_user_organization_device_and_target_tenant() {
        let summary = summary();
        let device = ObjectId([3; 16]);
        let valid = envelope(
            summary.user_id,
            summary.organization_id,
            device,
            summary.organization_id,
        );
        assert!(
            DesktopCommandQueryAdapter::validate_command_actor(&valid, &summary, device).is_ok()
        );

        let wrong_user = envelope(
            ObjectId([9; 16]),
            summary.organization_id,
            device,
            summary.organization_id,
        );
        assert!(
            DesktopCommandQueryAdapter::validate_command_actor(&wrong_user, &summary, device)
                .is_err()
        );

        let wrong_org = envelope(
            summary.user_id,
            ObjectId([8; 16]),
            device,
            summary.organization_id,
        );
        assert!(
            DesktopCommandQueryAdapter::validate_command_actor(&wrong_org, &summary, device)
                .is_err()
        );

        let wrong_device = envelope(
            summary.user_id,
            summary.organization_id,
            ObjectId([7; 16]),
            summary.organization_id,
        );
        assert!(DesktopCommandQueryAdapter::validate_command_actor(
            &wrong_device,
            &summary,
            device
        )
        .is_err());

        let wrong_target_tenant = envelope(
            summary.user_id,
            summary.organization_id,
            device,
            ObjectId([6; 16]),
        );
        assert!(DesktopCommandQueryAdapter::validate_command_actor(
            &wrong_target_tenant,
            &summary,
            device
        )
        .is_err());
    }

    #[test]
    fn list_query_targets_are_scoped_to_active_user_or_organization() {
        let summary = summary();
        assert_eq!(
            validate_list_query_target("ListNotifications", summary.user_id, &summary),
            Ok(true)
        );
        assert!(
            validate_list_query_target("ListNotifications", summary.organization_id, &summary)
                .is_err()
        );
        for query_type in [
            "ListMissions",
            "ListTasks",
            "ListConversations",
            "ListMessages",
        ] {
            assert_eq!(
                validate_list_query_target(query_type, summary.organization_id, &summary),
                Ok(true)
            );
            assert!(validate_list_query_target(query_type, summary.user_id, &summary).is_err());
            assert!(validate_list_query_target(query_type, ObjectId([9; 16]), &summary).is_err());
        }
        assert_eq!(
            validate_list_query_target("GetMission", summary.organization_id, &summary),
            Ok(false)
        );
    }
}
