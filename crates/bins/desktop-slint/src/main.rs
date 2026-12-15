//! ONYX Desktop Slint host.
//!
//! The native shell owns startup, session restoration, authentication, and
//! the session-bound command/query adapter. Secrets remain in Rust and the
//! platform keyring; Slint receives presentation-only state.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::time::Duration;

use adapter::DesktopCommandQueryAdapter;
use client_composition::preferences::{
    Language as PreferenceLanguage, Preferences, PreferencesStore, Theme as PreferenceTheme,
};
use composition::{LoginFailure, PasswordFailure, SlintComposition};
use i18n::{text, Lang};
use slint::{ModelRc, VecModel};
use platform_contracts::CommandEnvelope;
use platform_kernel::ObjectId;
use serde_json::Value;

pub mod adapter;
pub mod composition;
pub mod desktop_views;
pub mod device;
mod i18n;
mod i18n_catalog;

slint::include_modules!();

type SharedComposition = Arc<Mutex<Option<Arc<SlintComposition>>>>;

fn apply_language(ui: &DesktopWindow, lang: Lang) {
    let s = ui.global::<Strings>();
    s.set_s_app_name(text(lang, "app.name").into());
    s.set_s_approvals_notawaitingapproval(text(lang, "approvals.notAwaitingApproval").into());
    s.set_s_approvals_title(text(lang, "approvals.title").into());
    s.set_s_auth_changepasswordbody(text(lang, "auth.changePasswordBody").into());
    s.set_s_auth_changepasswordsubmit(text(lang, "auth.changePasswordSubmit").into());
    s.set_s_auth_changepasswordtitle(text(lang, "auth.changePasswordTitle").into());
    s.set_s_auth_changingpassword(text(lang, "auth.changingPassword").into());
    s.set_s_auth_currentpassword(text(lang, "auth.currentPassword").into());
    s.set_s_auth_logout(text(lang, "auth.logOut").into());
    s.set_s_auth_newpassword(text(lang, "auth.newPassword").into());
    s.set_s_auth_password(text(lang, "auth.password").into());
    s.set_s_auth_signin(text(lang, "auth.signIn").into());
    s.set_s_auth_signingin(text(lang, "auth.signingIn").into());
    s.set_s_auth_signingout(text(lang, "auth.signingOut").into());
    s.set_s_auth_signintoonyx(text(lang, "auth.signInToOnyx").into());
    s.set_s_auth_signout(text(lang, "auth.signOut").into());
    s.set_s_auth_staffidentifier(text(lang, "auth.staffIdentifier").into());
    s.set_s_auth_useorgcredentialsnative(text(lang, "auth.useOrgCredentialsNative").into());
    s.set_s_common_accept(text(lang, "common.accept").into());
    s.set_s_common_account(text(lang, "common.account").into());
    s.set_s_common_addmemberuserid(text(lang, "common.addMemberUserId").into());
    s.set_s_common_approve(text(lang, "common.approve").into());
    s.set_s_common_close(text(lang, "common.close").into());
    s.set_s_common_connections(text(lang, "common.connections").into());
    s.set_s_common_createconversation(text(lang, "common.createConversation").into());
    s.set_s_common_creating(text(lang, "common.creating").into());
    s.set_s_common_decline(text(lang, "common.decline").into());
    s.set_s_common_edit(text(lang, "common.edit").into());
    s.set_s_common_english(text(lang, "common.english").into());
    s.set_s_common_farsi(text(lang, "common.farsi").into());
    s.set_s_common_loading(text(lang, "common.loading").into());
    s.set_s_common_lookupbyconversationid(text(lang, "common.lookupByConversationId").into());
    s.set_s_common_messagetextplaceholder(text(lang, "common.messageTextPlaceholder").into());
    s.set_s_common_parentsupergroupid(text(lang, "common.parentSupergroupId").into());
    s.set_s_common_redact(text(lang, "common.redact").into());
    s.set_s_common_refresh(text(lang, "common.refresh").into());
    s.set_s_common_reject(text(lang, "common.reject").into());
    s.set_s_common_retry(text(lang, "common.retry").into());
    s.set_s_common_sendconnectionrequest(text(lang, "common.sendConnectionRequest").into());
    s.set_s_common_upload(text(lang, "common.upload").into());
    s.set_s_common_uploading(text(lang, "common.uploading").into());
    s.set_s_common_viewmessagebyid(text(lang, "common.viewMessageById").into());
    s.set_s_common_viewrequestbyid(text(lang, "common.viewRequestById").into());
    s.set_s_dashboard_commandcenteroverview(text(lang, "dashboard.commandCenterOverview").into());
    s.set_s_dashboard_openconflicts(text(lang, "dashboard.openConflicts").into());
    s.set_s_dashboard_openmissions(text(lang, "dashboard.openMissions").into());
    s.set_s_dashboard_opentasks(text(lang, "dashboard.openTasks").into());
    s.set_s_dashboard_pendingoutbox(text(lang, "dashboard.pendingOutbox").into());
    s.set_s_dashboard_reviewapprovals(text(lang, "dashboard.reviewApprovals").into());
    s.set_s_dashboard_syncstatus(text(lang, "dashboard.syncStatus").into());
    s.set_s_dashboard_title(text(lang, "dashboard.title").into());
    s.set_s_files_archive(text(lang, "files.archive").into());
    s.set_s_files_contenthash(text(lang, "files.contentHash").into());
    s.set_s_files_downloadfile(text(lang, "files.downloadFile").into());
    s.set_s_files_lookupbyfileid(text(lang, "files.lookupByFileId").into());
    s.set_s_files_quarantine(text(lang, "files.quarantine").into());
    s.set_s_files_revoke(text(lang, "files.revoke").into());
    s.set_s_files_title(text(lang, "files.title").into());
    s.set_s_files_uploadfile(text(lang, "files.uploadFile").into());
    s.set_s_files_useridplaceholder(text(lang, "files.userIdPlaceholder").into());
    s.set_s_language_note(text(lang, "language.note").into());
    s.set_s_language_title(text(lang, "language.title").into());
    s.set_s_missions_createmission(text(lang, "missions.createMission").into());
    s.set_s_missions_lookupbymissionid(text(lang, "missions.lookupByMissionId").into());
    s.set_s_missions_nameplaceholder(text(lang, "missions.namePlaceholder").into());
    s.set_s_missions_nomissionsyet(text(lang, "missions.noMissionsYet").into());
    s.set_s_missions_title(text(lang, "missions.title").into());
    s.set_s_nav_approvals(text(lang, "nav.approvals").into());
    s.set_s_nav_files(text(lang, "nav.files").into());
    s.set_s_nav_menu(text(lang, "nav.menu").into());
    s.set_s_nav_messaging(text(lang, "nav.messaging").into());
    s.set_s_nav_missions(text(lang, "nav.missions").into());
    s.set_s_nav_notifications(text(lang, "nav.notifications").into());
    s.set_s_nav_overview(text(lang, "nav.overview").into());
    s.set_s_nav_settings(text(lang, "nav.settings").into());
    s.set_s_nav_tasks(text(lang, "nav.tasks").into());
    s.set_s_notifications_acknowledge(text(lang, "notifications.acknowledge").into());
    s.set_s_notifications_desktoplocalreplicanote(
        text(lang, "notifications.desktopLocalReplicaNote").into(),
    );
    s.set_s_notifications_title(text(lang, "notifications.title").into());
    s.set_s_settings_cloudservicenote(text(lang, "settings.cloudServiceNote").into());
    s.set_s_settings_notificationsfuturemodule(
        text(lang, "settings.notificationsFutureModule").into(),
    );
    s.set_s_settings_notificationstitle(text(lang, "settings.notificationsTitle").into());
    s.set_s_settings_title(text(lang, "settings.title").into());
    s.set_s_status_submitted(text(lang, "status.submitted").into());
    s.set_s_tasks_createtask(text(lang, "tasks.createTask").into());
    s.set_s_tasks_descriptionplaceholder(text(lang, "tasks.descriptionPlaceholder").into());
    s.set_s_tasks_lookupbytaskid(text(lang, "tasks.lookupByTaskId").into());
    s.set_s_tasks_notasks(text(lang, "tasks.noTasks").into());
    s.set_s_tasks_title(text(lang, "tasks.title").into());
    s.set_s_tasks_titleplaceholder(text(lang, "tasks.titlePlaceholder").into());
    s.set_s_theme_dark(text(lang, "theme.dark").into());
    s.set_s_theme_light(text(lang, "theme.light").into());
    s.set_s_theme_title(text(lang, "theme.title").into());
}

fn apply_preferences(ui: &DesktopWindow, preferences: Preferences) {
    let lang = match preferences.language {
        PreferenceLanguage::En => Lang::En,
        PreferenceLanguage::Fa => Lang::Fa,
    };
    apply_language(ui, lang);
    ui.global::<Theme>()
        .set_dark(preferences.theme == PreferenceTheme::Dark);
}

fn persist_preferences(store: &Option<PreferencesStore>, preferences: Preferences) {
    if let Some(store) = store {
        // Preference persistence failure must not block UI use or sign out.
        let _ = store.save(preferences);
    }
}


fn current_composition(state: &SharedComposition) -> Option<Arc<SlintComposition>> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

/// Queue UI state only while the session witness captured by the producer is
/// still the live authenticated publication. The check must run inside the
/// event-loop closure because logout or same-user reauthentication may happen
/// after the closure is queued.
fn invoke_session_publication(
    weak: slint::Weak<DesktopWindow>,
    authority: Arc<desktop_session::session_authority::SessionAuthority>,
    generation: u64,
    publish: impl FnOnce(&DesktopWindow) + Send + 'static,
) {
    let _ = slint::invoke_from_event_loop(move || {
        if authority.is_publication_current(generation, true) {
            if let Some(ui) = weak.upgrade() {
                publish(&ui);
            }
        }
    });
}

fn send_adapter_response(
    weak: slint::Weak<DesktopWindow>,
    request_id: String,
    result: Result<serde_json::Value, String>,
) {
    let response = match result {
        Ok(value) => serde_json::json!({
            "request_id": request_id,
            "ok": true,
            "result": value,
        }),
        Err(error) => serde_json::json!({
            "request_id": request_id,
            "ok": false,
            "error": error,
        }),
    };
    let serialized = serde_json::to_string(&response).unwrap_or_else(|error| {
        format!(r#"{{"ok":false,"error":"response serialization failed: {error}"}}"#)
    });
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(ui) = weak.upgrade() {
            ui.set_adapter_response(serialized.into());
        }
    });
}

fn start_startup(
    handle: tokio::runtime::Handle,
    state: SharedComposition,
    weak: slint::Weak<DesktopWindow>,
    notification_monitor_started: Arc<AtomicBool>,
) {
    if let Some(ui) = weak.upgrade() {
        ui.set_startup_message("Preparing the secure ONYX workspace…".into());
        ui.set_startup_error("".into());
    }

    let monitor_handle = handle.clone();
    handle.spawn(async move {
        match SlintComposition::open().await {
            Ok(composition) => {
                let summary = composition.current_summary().await;
                *state
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(composition);

                start_notification_monitor(
                    monitor_handle,
                    Arc::clone(&state),
                    weak.clone(),
                    Arc::clone(&notification_monitor_started),
                );

                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        ui.set_startup_ready(true);
                        match summary {
                            Some(summary) => {
                                ui.set_authenticated(true);
                                ui.set_display_name(summary.username.into());
                                ui.set_organization_label(
                                    summary.organization_id.to_string().into(),
                                );
                                ui.set_must_change_password(summary.must_change_password);
                                ui.set_status("Restored the secure session.".into());
                            }
                            None => {
                                ui.set_authenticated(false);
                                ui.set_must_change_password(false);
                                ui.set_status("Sign in to your organization.".into());
                            }
                        }
                    }
                });
            }
            Err(error) => {
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        ui.set_startup_error(format!("ONYX could not initialize: {error}").into());
                    }
                });
            }
        }
    });
}

fn start_notification_monitor(
    handle: tokio::runtime::Handle,
    state: SharedComposition,
    weak: slint::Weak<DesktopWindow>,
    started: Arc<AtomicBool>,
) {
    if started.swap(true, Ordering::AcqRel) {
        return;
    }

    handle.spawn(async move {
        loop {
            let Some(composition) = current_composition(&state) else {
                tokio::time::sleep(Duration::from_millis(500)).await;
                continue;
            };
            let Some(summary) = composition.current_summary().await else {
                tokio::time::sleep(Duration::from_millis(500)).await;
                continue;
            };
            let Some(generation) = composition.session.current_generation().await else {
                continue;
            };
            let adapter = DesktopCommandQueryAdapter::new(Arc::clone(&composition));
            let mut subscription = match adapter.subscribe_events().await {
                Ok(subscription) => subscription,
                Err(error) => {
                    tracing::warn!(%error, "could not subscribe to notification invalidation events");
                    tokio::time::sleep(Duration::from_secs(2)).await;
                    continue;
                }
            };
            let subscribed_organization = summary.organization_id;

            loop {
                tokio::select! {
                    event = subscription.recv() => {
                        let Some(event) = event else {
                            break;
                        };
                        let is_notification = event
                            .pointer("/aggregate_ref/type")
                            .and_then(Value::as_str)
                            == Some("notification");
                        if !is_notification {
                            continue;
                        }
                        let Some(current_summary) = composition.current_summary().await else {
                            break;
                        };
                        if current_summary.organization_id != subscribed_organization {
                            break;
                        }
                        if !composition
                            .session
                            .is_generation_current(generation)
                            .await
                        {
                            break;
                        }
                        let adapter = DesktopCommandQueryAdapter::new(Arc::clone(&composition));
                        let inbox = adapter
                            .execute_query("ListNotifications", current_summary.user_id)
                            .await;
                        let authority = Arc::clone(&composition.session);
                        invoke_session_publication(
                            weak.clone(),
                            authority.clone(),
                            authority.publication_witness(generation),
                            move |ui| update_notification_inbox(ui, inbox),
                        );
                    }
                    _ = tokio::time::sleep(Duration::from_secs(2)) => {
                        let current_summary = composition.current_summary().await;
                        if current_summary
                            .as_ref()
                            .map(|current| current.organization_id)
                            != Some(subscribed_organization)
                        {
                            break;
                        }
                    }
                }
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    });
}

fn reset_session_ui(ui: &DesktopWindow) {
    ui.set_busy(false);
    ui.set_authenticated(false);
    ui.set_must_change_password(false);
    ui.set_display_name("".into());
    ui.set_organization_label("".into());
    ui.set_organization("".into());
    ui.set_username("".into());
    ui.set_password("".into());
    ui.set_current_password("".into());
    ui.set_new_password("".into());
    ui.set_sync_status_text("Waiting for session".into());
    ui.set_sync_pending_count("0".into());
    ui.set_sync_conflict_count("0".into());
    ui.set_mission_id_input("".into());
    ui.set_mission_name_input("".into());
    ui.set_mission_description_input("".into());
    ui.set_mission_detail_title("".into());
    ui.set_mission_detail_status("".into());
    ui.set_mission_detail_description("".into());
    ui.set_mission_detail_visible(false);
    ui.set_mission_detail_message("Sign in to load a mission.".into());
    ui.set_task_id_input("".into());
    ui.set_task_title_input("".into());
    ui.set_task_description_input("".into());
    ui.set_task_mission_id_input("".into());
    ui.set_task_detail_title("".into());
    ui.set_task_detail_status("".into());
    ui.set_task_detail_description("".into());
    ui.set_task_detail_visible(false);
    ui.set_task_detail_message("Sign in to load a task.".into());
    ui.set_approval_id_input("".into());
    ui.set_approval_reason_input("".into());
    ui.set_approval_detail_title("".into());
    ui.set_approval_detail_status("".into());
    ui.set_approval_detail_description("".into());
    ui.set_approval_detail_visible(false);
    ui.set_approval_detail_message("Sign in to review a task.".into());
    ui.set_notification_inbox_text("Sign in to load notifications.".into());
    ui.set_notification_id_input("".into());
    ui.set_notification_message("Sign in to load notifications.".into());
    ui.set_file_content_hash_input("".into());
    ui.set_file_message("Sign in to transfer files.".into());
    ui.set_messaging_conversation_type("Channel".into());
    ui.set_messaging_parent_supergroup_id("".into());
    ui.set_messaging_conversation_id("".into());
    ui.set_messaging_member_user_id("".into());
    ui.set_messaging_message_text("".into());
    ui.set_messaging_message_id("".into());
    ui.set_messaging_message_secondary("".into());
    ui.set_messaging_recipient_user_id("".into());
    ui.set_messaging_connection_request_id("".into());
    ui.set_messaging_action_result("Sign in to use Messaging and Connections.".into());
    ui.set_conversation_list_text("Sign in to load conversations.".into());
    ui.set_selected_conversation_id("".into());
    ui.set_message_list_conversation_id("".into());
    ui.set_message_list_text("Sign in to load messages.".into());
    ui.set_task_list_text("Sign in to load tasks.".into());
    ui.set_mission_list_text("Sign in to load missions.".into());
    ui.set_mission_items(ModelRc::new(VecModel::from(Vec::<MissionListItem>::new())));
    ui.set_task_items(ModelRc::new(VecModel::from(Vec::<TaskListItem>::new())));
    ui.set_conversation_items(ModelRc::new(VecModel::from(Vec::<ConversationListItem>::new())));
    ui.set_file_asset_id_input("".into());
    ui.set_adapter_response("".into());
    ui.set_active_page("Overview".into());
}

fn start_sync_monitor(
    handle: tokio::runtime::Handle,
    state: SharedComposition,
    weak: slint::Weak<DesktopWindow>,
) {
    handle.spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(5));
        loop {
            interval.tick().await;
            let Some(composition) = current_composition(&state) else {
                continue;
            };
            let generation = composition.session.current_generation().await;
            // Single-flight authority applies expiry, backoff and no-replay checks.
            let _ = composition.session.current_access_token().await;
            let connectivity = composition.session.connectivity().await;
            if connectivity
                == desktop_session::session_authority::SessionConnectivity::AuthenticationRequired
            {
                if composition.retire_invalidated_runtime().await {
                    let weak = weak.clone();
                    let publication_generation = composition.session.publication_generation();
                    let authority = Arc::clone(&composition.session);
                    let _ = slint::invoke_from_event_loop(move || {
                        if authority.is_unauthenticated_publication(publication_generation) {
                            if let Some(ui) = weak.upgrade() {
                                reset_session_ui(&ui);
                                ui.set_status("Session ended. Sign in again.".into());
                            }
                        }
                    });
                }
                continue;
            }
            let adapter = DesktopCommandQueryAdapter::new(Arc::clone(&composition));
            if let Ok(status) = adapter.get_sync_status().await {
                let Some(generation) = generation else {
                    continue;
                };
                if !composition.session.is_generation_current(generation).await {
                    continue;
                }
                use desktop_session::session_authority::SessionConnectivity;
                let status_text = match connectivity {
                    SessionConnectivity::AuthenticationRequired => "Authentication required",
                    SessionConnectivity::OfflineDegraded => "Offline — local session retained",
                    SessionConnectivity::ReauthenticationRequired => {
                        "Sign out and sign in to restore remote access"
                    }
                    SessionConnectivity::Reconnecting => "Reconnecting",
                    SessionConnectivity::Ready if status.online => "Connected",
                    SessionConnectivity::Ready => "Disconnected",
                }
                .to_string();
                let pending = status.pending_outbox_count.to_string();
                let conflicts = status.open_conflict_count.to_string();
                let authority = Arc::clone(&composition.session);
                invoke_session_publication(
                    weak.clone(),
                    authority.clone(),
                    authority.publication_witness(generation),
                    move |ui| {
                        ui.set_sync_status_text(status_text.into());
                        ui.set_sync_pending_count(pending.into());
                        ui.set_sync_conflict_count(conflicts.into());
                    },
                );
            }
            // A transient failure intentionally retains the last good snapshot.
        }
    });
}

fn update_mission_view(
    ui: &DesktopWindow,
    result: Result<Option<desktop_views::LoadedAggregateView>, String>,
) {
    match result {
        Ok(Some(view)) => {
            ui.set_mission_detail_title(
                desktop_views::aggregate_string(&view.aggregate, "name", "Unnamed mission").into(),
            );
            ui.set_mission_detail_status(
                desktop_views::aggregate_string(&view.aggregate, "status", "Unknown").into(),
            );
            ui.set_mission_detail_description(
                desktop_views::aggregate_optional_string(&view.aggregate, "description").into(),
            );
            ui.set_mission_detail_version(view.version.to_string().into());
            ui.set_mission_detail_lifecycle(view.lifecycle_epoch.to_string().into());
            ui.set_mission_detail_authority(view.authority_epoch.to_string().into());
            ui.set_mission_detail_visible(true);
            ui.set_mission_detail_message("Mission loaded.".into());
        }
        Ok(None) => {
            ui.set_mission_detail_visible(false);
            ui.set_mission_detail_message("No mission was found for this ID.".into());
        }
        Err(error) => {
            ui.set_mission_detail_visible(false);
            ui.set_mission_detail_message(format!("Could not load mission: {error}").into());
        }
    }
}

fn update_task_view(
    ui: &DesktopWindow,
    task_state: &Arc<Mutex<Option<(ObjectId, u64)>>>,
    target_id: ObjectId,
    result: Result<Option<desktop_views::LoadedAggregateView>, String>,
) {
    match result {
        Ok(Some(view)) => {
            *task_state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) =
                Some((target_id, view.version));
            ui.set_task_detail_title(
                desktop_views::aggregate_string(&view.aggregate, "title", "(untitled)").into(),
            );
            ui.set_task_detail_status(
                desktop_views::aggregate_string(&view.aggregate, "status", "Unknown").into(),
            );
            ui.set_task_detail_description(
                desktop_views::aggregate_optional_string(&view.aggregate, "description").into(),
            );
            ui.set_task_detail_version(view.version.to_string().into());
            ui.set_task_detail_lifecycle(view.lifecycle_epoch.to_string().into());
            ui.set_task_detail_authority(view.authority_epoch.to_string().into());
            ui.set_task_detail_visible(true);
            ui.set_task_detail_message("Task loaded.".into());
        }
        Ok(None) => {
            *task_state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            ui.set_task_detail_visible(false);
            ui.set_task_detail_message("No task was found for this ID.".into());
        }
        Err(error) => {
            *task_state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            ui.set_task_detail_visible(false);
            ui.set_task_detail_message(format!("Could not load task: {error}").into());
        }
    }
}

fn update_approval_view(
    ui: &DesktopWindow,
    approval_state: &Arc<Mutex<Option<(ObjectId, u64)>>>,
    target_id: ObjectId,
    result: Result<Option<desktop_views::LoadedAggregateView>, String>,
) {
    match result {
        Ok(Some(view)) => {
            let title = desktop_views::aggregate_string(&view.aggregate, "title", "(untitled)");
            let status = desktop_views::aggregate_string(&view.aggregate, "status", "Unknown");
            let description =
                desktop_views::aggregate_optional_string(&view.aggregate, "description");
            *approval_state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) =
                Some((target_id, view.version));
            ui.set_approval_detail_title(title.into());
            ui.set_approval_detail_status(status.into());
            ui.set_approval_detail_description(description.into());
            ui.set_approval_detail_version(view.version.to_string().into());
            ui.set_approval_detail_visible(true);
            ui.set_approval_detail_message("Task loaded for review.".into());
        }
        Ok(None) => {
            *approval_state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            ui.set_approval_detail_visible(false);
            ui.set_approval_detail_message("No task was found for this ID.".into());
        }
        Err(error) => {
            *approval_state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            ui.set_approval_detail_visible(false);
            ui.set_approval_detail_message(format!("Could not load task: {error}").into());
        }
    }
}

fn update_notification_inbox(ui: &DesktopWindow, result: Result<serde_json::Value, String>) {
    match result {
        Ok(value) => {
            let notifications = value
                .pointer("/aggregate/notifications")
                .and_then(Value::as_array);
            let Some(notifications) = notifications else {
                ui.set_notification_inbox_text(
                    "The notification query returned an invalid inbox.".into(),
                );
                ui.set_notification_message("Could not read notifications.".into());
                return;
            };
            if notifications.is_empty() {
                ui.set_notification_inbox_text("No notifications.".into());
            } else {
                let rendered = notifications
                    .iter()
                    .map(|notification| {
                        let title =
                            desktop_views::aggregate_string(notification, "title", "(untitled)");
                        let message =
                            desktop_views::aggregate_optional_string(notification, "message");
                        let priority =
                            desktop_views::aggregate_string(notification, "priority", "normal");
                        let status =
                            desktop_views::aggregate_string(notification, "status", "unknown");
                        let id = notification
                            .get("id")
                            .and_then(|id| serde_json::to_string(id).ok())
                            .unwrap_or_else(|| "(missing ID)".to_string());
                        format!("{title} [{priority}] — {status}\n{message}\nID: {id}\n")
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                ui.set_notification_inbox_text(rendered.into());
            }
            ui.set_notification_message(
                "Inbox refreshed from the local organization replica.".into(),
            );
        }
        Err(error) => {
            ui.set_notification_inbox_text("Notifications are unavailable.".into());
            ui.set_notification_message(format!("Could not load notifications: {error}").into());
        }
    }
}

async fn run_file_action(
    composition: Arc<SlintComposition>,
    action: &str,
    first: &str,
    second: &str,
) -> Result<String, String> {
    let summary = composition
        .current_summary()
        .await
        .ok_or_else(|| "an authenticated session is required".to_string())?;
    let adapter = DesktopCommandQueryAdapter::new(Arc::clone(&composition));
    let parse_id = |raw: &str, field: &str| {
        desktop_views::parse_object_id_wire(raw)
            .map_err(|error| format!("invalid {field}: {error}"))
    };
    let id = parse_id(first, "file asset ID")?;
    if action == "lookup-file" {
        let view = adapter
            .execute_query("GetFileAsset", id)
            .await
            .and_then(decode_loaded_aggregate)?
            .ok_or_else(|| "no file asset found for this ID".to_string())?;
        let name = desktop_views::aggregate_string(&view.aggregate, "file_name", "(unnamed)");
        let mime = desktop_views::aggregate_string(&view.aggregate, "mime_type", "unknown");
        let status = desktop_views::aggregate_string(&view.aggregate, "status", "Unknown");
        let versions = view
            .aggregate
            .get("versions")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .enumerate()
                    .map(|(index, item)| {
                        let hash = item
                            .get("content_hash")
                            .and_then(Value::as_str)
                            .map(str::to_owned)
                            .or_else(|| {
                                item.get("content_hash")
                                    .and_then(|value| value.get(0))
                                    .and_then(Value::as_str)
                                    .map(str::to_owned)
                            })
                            .unwrap_or_else(|| "(hash unavailable)".to_string());
                        let size = item.get("size_bytes").and_then(Value::as_u64).unwrap_or(0);
                        format!("Version {}: {} bytes — {}", index + 1, size, hash)
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_else(|| "No versions.".to_string());
        return Ok(format!(
            "{name}\nStatus: {status}\nType: {mime}\nVersion: {}\nLifecycle: {}\nAsset ID: {}\n{versions}",
            view.version,
            view.lifecycle_epoch,
            serde_json::to_string(&id).unwrap_or_default()
        ));
    }
    let view = adapter
        .execute_query("GetFileAsset", id)
        .await
        .and_then(decode_loaded_aggregate)?
        .ok_or_else(|| "no file asset found for this ID".to_string())?;
    let (command, payload) = match action {
        "grant-file-access" | "revoke-file-access" => {
            let user_id = parse_id(second, "user ID")?;
            let command = if action == "grant-file-access" {
                "GrantFileAccess"
            } else {
                "RevokeFileAccess"
            };
            let mut command_payload = serde_json::Map::new();
            command_payload.insert(command.to_string(), serde_json::json!({"user_id": user_id}));
            (command, Value::Object(command_payload))
        }
        "quarantine-file" if !second.trim().is_empty() => (
            "QuarantineFile",
            serde_json::json!({"QuarantineFile": {"reason": second}}),
        ),
        "archive-file" => (
            "ArchiveFile",
            serde_json::json!({"ArchiveFile": {"reason": null}}),
        ),
        "quarantine-file" => return Err("a quarantine reason is required".to_string()),
        _ => return Err("unsupported file action".to_string()),
    };
    let mut envelope = desktop_views::command_envelope(
        &summary,
        composition.device_id(),
        command,
        "file_asset",
        id,
        view.version,
        payload,
    );
    envelope.expected_lifecycle_epoch = platform_kernel::LifecycleEpoch(view.lifecycle_epoch);
    adapter.execute_command(envelope).await?;
    Ok(format!(
        "{command} completed. Refresh the file asset to confirm its state."
    ))
}

fn ensure_parent_supergroup_membership(
    parent_aggregate: &Value,
    user_id: ObjectId,
) -> Result<(), String> {
    let conversation_type =
        desktop_views::aggregate_string(parent_aggregate, "conversation_type", "Unknown");
    if conversation_type != "Supergroup" {
        return Err("SubTeam parent must resolve to a Supergroup".to_string());
    }
    let members = parent_aggregate
        .get("members")
        .and_then(Value::as_array)
        .ok_or_else(|| "parent Supergroup membership is unavailable".to_string())?;
    let user_id = serde_json::to_value(user_id).map_err(|error| error.to_string())?;
    if !members.contains(&user_id) {
        return Err("target user is not a member of the parent Supergroup".to_string());
    }
    Ok(())
}

async fn run_messaging_action(
    composition: Arc<SlintComposition>,
    action: &str,
    first: &str,
    second: &str,
    _third: &str,
) -> Result<String, String> {
    let summary = composition
        .current_summary()
        .await
        .ok_or_else(|| "an authenticated session is required".to_string())?;
    let adapter = DesktopCommandQueryAdapter::new(Arc::clone(&composition));
    let parse_id = |raw: &str, field: &str| {
        desktop_views::parse_object_id_wire(raw)
            .map_err(|error| format!("invalid {field}: {error}"))
    };
    match action {
        "create-conversation" => {
            let parent = match first {
                "SubTeam" => {
                    let parent_id = parse_id(second, "parent Supergroup ID")?;
                    let parent = adapter
                        .execute_query("GetConversation", parent_id)
                        .await
                        .and_then(decode_loaded_aggregate)?
                        .ok_or_else(|| {
                            "parent Supergroup is not available in the local replica".to_string()
                        })?;
                    ensure_parent_supergroup_membership(&parent.aggregate, summary.user_id)?;
                    serde_json::to_value(parent_id).map_err(|error| error.to_string())?
                }
                "Direct" | "Channel" | "Supergroup" => {
                    if !second.trim().is_empty() {
                        return Err(
                            "a parent Supergroup ID is only valid for a SubTeam".to_string()
                        );
                    }
                    Value::Null
                }
                _ => return Err("unsupported conversation type".to_string()),
            };
            let target_id = ObjectId::new_random();
            let envelope = desktop_views::command_envelope(
                &summary,
                composition.device_id(),
                "CreateConversation",
                "conversation",
                target_id,
                0,
                serde_json::json!({
                    "CreateConversation": {
                        "conversation_type": first,
                        "parent_supergroup": parent
                    }
                }),
            );
            let result = adapter.execute_command(envelope).await?;
            let id = result
                .get("conversation_id")
                .cloned()
                .ok_or_else(|| "CreateConversation returned no conversation_id".to_string())?;
            Ok(format!(
                "Conversation created. ID: {}",
                serde_json::to_string(&id).unwrap_or_default()
            ))
        }
        "lookup-conversation" => {
            let id = parse_id(first, "conversation ID")?;
            let view = adapter
                .execute_query("GetConversation", id)
                .await
                .and_then(decode_loaded_aggregate)?
                .ok_or_else(|| "no conversation found for this ID".to_string())?;
            let kind =
                desktop_views::aggregate_string(&view.aggregate, "conversation_type", "Unknown");
            let members = view
                .aggregate
                .get("members")
                .and_then(Value::as_array)
                .map(Vec::len)
                .unwrap_or(0);
            Ok(format!(
                "Conversation: {kind}\nMembers: {members}\nVersion: {}\nLifecycle: {}\nID: {}",
                view.version,
                view.lifecycle_epoch,
                serde_json::to_string(&id).unwrap_or_default()
            ))
        }
        "add-member" => {
            let id = parse_id(first, "conversation ID")?;
            let user_id = parse_id(second, "member user ID")?;
            let view = adapter
                .execute_query("GetConversation", id)
                .await
                .and_then(decode_loaded_aggregate)?
                .ok_or_else(|| "no conversation found for this ID".to_string())?;
            let conversation_type =
                desktop_views::aggregate_string(&view.aggregate, "conversation_type", "Unknown");
            let parent_member = if conversation_type == "SubTeam" {
                let parent_id_value = view
                    .aggregate
                    .get("parent_supergroup")
                    .cloned()
                    .filter(|value| !value.is_null())
                    .ok_or_else(|| "SubTeam has no parent Supergroup reference".to_string())?;
                let parent_id: ObjectId = serde_json::from_value(parent_id_value)
                    .map_err(|error| format!("invalid parent Supergroup ID: {error}"))?;
                let parent = adapter
                    .execute_query("GetConversation", parent_id)
                    .await
                    .and_then(decode_loaded_aggregate)?
                    .ok_or_else(|| {
                        "parent Supergroup is not available in the local replica".to_string()
                    })?;
                ensure_parent_supergroup_membership(&parent.aggregate, user_id)?;
                true
            } else {
                false
            };
            let mut envelope = desktop_views::command_envelope(
                &summary,
                composition.device_id(),
                "AddMember",
                "conversation",
                id,
                view.version,
                serde_json::json!({
                    "AddMember": {
                        "user_id": user_id,
                        "is_parent_supergroup_member": parent_member
                    }
                }),
            );
            envelope.expected_lifecycle_epoch =
                platform_kernel::LifecycleEpoch(view.lifecycle_epoch);
            adapter.execute_command(envelope).await?;
            Ok(
                "Member added. Re-open the conversation to confirm the updated membership."
                    .to_string(),
            )
        }
        "post-message" => {
            let conversation_id = parse_id(first, "conversation ID")?;
            if second.trim().is_empty() {
                return Err("message text cannot be empty".to_string());
            }
            let envelope = desktop_views::command_envelope(
                &summary,
                composition.device_id(),
                "PostMessage",
                "message",
                ObjectId::new_random(),
                0,
                serde_json::json!({
                    "PostMessage": {
                        "conversation_id": conversation_id,
                        "body": second
                    }
                }),
            );
            let result = adapter.execute_command(envelope).await?;
            let id = result
                .get("message_id")
                .cloned()
                .ok_or_else(|| "PostMessage returned no message_id".to_string())?;
            Ok(format!(
                "Message posted. ID: {}",
                serde_json::to_string(&id).unwrap_or_default()
            ))
        }
        "lookup-message" => {
            let id = parse_id(first, "message ID")?;
            let view = adapter
                .execute_query("GetMessage", id)
                .await
                .and_then(decode_loaded_aggregate)?
                .ok_or_else(|| "no message found for this ID".to_string())?;
            let status = desktop_views::aggregate_string(&view.aggregate, "status", "Unknown");
            let body = desktop_views::aggregate_optional_string(&view.aggregate, "body");
            Ok(format!(
                "Message status: {status}\nVersion: {}\n{body}",
                view.version
            ))
        }
        "edit-message" | "redact-message" | "add-reaction" | "remove-reaction" => {
            let id = parse_id(first, "message ID")?;
            let view = adapter
                .execute_query("GetMessage", id)
                .await
                .and_then(decode_loaded_aggregate)?
                .ok_or_else(|| "no message found for this ID".to_string())?;
            let (command, payload) = match action {
                "edit-message" if !second.trim().is_empty() => (
                    "EditMessage",
                    serde_json::json!({"EditMessage": {"new_body": second}}),
                ),
                "edit-message" => return Err("new message text cannot be empty".to_string()),
                "redact-message" if !second.trim().is_empty() => (
                    "RedactMessage",
                    serde_json::json!({"RedactMessage": {"reason": second}}),
                ),
                "redact-message" => return Err("a redaction reason is required".to_string()),
                "add-reaction" if !second.trim().is_empty() => (
                    "AddReaction",
                    serde_json::json!({"AddReaction": {"emoji_code": second}}),
                ),
                "remove-reaction" if !second.trim().is_empty() => (
                    "RemoveReaction",
                    serde_json::json!({"RemoveReaction": {"emoji_code": second}}),
                ),
                _ => return Err("a reaction code is required".to_string()),
            };
            let mut envelope = desktop_views::command_envelope(
                &summary,
                composition.device_id(),
                command,
                "message",
                id,
                view.version,
                payload,
            );
            envelope.expected_lifecycle_epoch =
                platform_kernel::LifecycleEpoch(view.lifecycle_epoch);
            adapter.execute_command(envelope).await?;
            Ok(format!(
                "{command} completed. Refresh the message to confirm its state."
            ))
        }
        "send-connection" => {
            let recipient_id = parse_id(first, "recipient user ID")?;
            let envelope = desktop_views::command_envelope(
                &summary,
                composition.device_id(),
                "SendConnectionRequest",
                "connection_request",
                ObjectId::new_random(),
                0,
                serde_json::json!({"SendConnectionRequest": {"recipient_id": recipient_id}}),
            );
            let result = adapter.execute_command(envelope).await?;
            let id = result
                .get("connection_request_id")
                .cloned()
                .ok_or_else(|| {
                    "SendConnectionRequest returned no connection_request_id".to_string()
                })?;
            Ok(format!(
                "Connection request sent. ID: {}",
                serde_json::to_string(&id).unwrap_or_default()
            ))
        }
        "lookup-connection" => {
            let id = parse_id(first, "connection request ID")?;
            let view = adapter
                .execute_query("GetConnectionRequest", id)
                .await
                .and_then(decode_loaded_aggregate)?
                .ok_or_else(|| "no connection request found for this ID".to_string())?;
            let status = desktop_views::aggregate_string(&view.aggregate, "status", "Unknown");
            Ok(format!(
                "Connection request status: {status}\nVersion: {}\nID: {}",
                view.version,
                serde_json::to_string(&id).unwrap_or_default()
            ))
        }
        "accept-connection" | "decline-connection" | "revoke-connection" => {
            let id = parse_id(first, "connection request ID")?;
            let view = adapter
                .execute_query("GetConnectionRequest", id)
                .await
                .and_then(decode_loaded_aggregate)?
                .ok_or_else(|| "no connection request found for this ID".to_string())?;
            let (command, payload) = match action {
                "accept-connection" => (
                    "AcceptConnectionRequest",
                    serde_json::json!({"AcceptConnectionRequest": null}),
                ),
                "decline-connection" => (
                    "DeclineConnectionRequest",
                    serde_json::json!({"DeclineConnectionRequest": null}),
                ),
                _ => (
                    "RevokeConnectionRequest",
                    serde_json::json!({"RevokeConnectionRequest": null}),
                ),
            };
            let mut envelope = desktop_views::command_envelope(
                &summary,
                composition.device_id(),
                command,
                "connection_request",
                id,
                view.version,
                payload,
            );
            envelope.expected_lifecycle_epoch =
                platform_kernel::LifecycleEpoch(view.lifecycle_epoch);
            adapter.execute_command(envelope).await?;
            Ok(format!(
                "{command} completed. Refresh the request to confirm its state."
            ))
        }
        _ => Err("unsupported messaging action".to_string()),
    }
}

fn decode_loaded_aggregate(
    value: Value,
) -> Result<Option<desktop_views::LoadedAggregateView>, String> {
    serde_json::from_value(value).map_err(|error| format!("invalid aggregate response: {error}"))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let ui = DesktopWindow::new()?;
    if let Some(label) = option_env!("ONYX_TEST_BUILD_LABEL") {
        ui.set_build_label(format!(" — {label}").into());
    }
    let preference_store = device::data_dir().ok().map(PreferencesStore::new);
    let initial_preferences = preference_store
        .as_ref()
        .map(PreferencesStore::load)
        .unwrap_or_default();
    apply_preferences(&ui, initial_preferences);
    let preference_store = Rc::new(preference_store);
    let current_preferences = Rc::new(Cell::new(initial_preferences));

    {
        let ui_ref = ui.as_weak();
        let preferences = Rc::clone(&current_preferences);
        let store = Rc::clone(&preference_store);
        ui.on_select_language(move |tag| {
            if let (Some(ui), Some(new_lang)) = (ui_ref.upgrade(), Lang::from_tag(tag.as_str())) {
                let mut updated = preferences.get();
                updated.language = match new_lang {
                    Lang::En => PreferenceLanguage::En,
                    Lang::Fa => PreferenceLanguage::Fa,
                };
                preferences.set(updated);
                apply_preferences(&ui, updated);
                persist_preferences(store.as_ref(), updated);
            }
        });
    }
    {
        let ui_ref = ui.as_weak();
        let preferences = Rc::clone(&current_preferences);
        let store = Rc::clone(&preference_store);
        ui.on_toggle_theme(move || {
            if let Some(ui) = ui_ref.upgrade() {
                let mut updated = preferences.get();
                updated.theme = match updated.theme {
                    PreferenceTheme::Light => PreferenceTheme::Dark,
                    PreferenceTheme::Dark => PreferenceTheme::Light,
                };
                preferences.set(updated);
                apply_preferences(&ui, updated);
                persist_preferences(store.as_ref(), updated);
            }
        });
    }

    let composition: SharedComposition = Arc::new(Mutex::new(None));
    let task_detail_state: Arc<Mutex<Option<(ObjectId, u64)>>> = Arc::new(Mutex::new(None));
    let approval_detail_state: Arc<Mutex<Option<(ObjectId, u64)>>> = Arc::new(Mutex::new(None));
    let notification_monitor_started = Arc::new(AtomicBool::new(false));

    let startup_state = Arc::clone(&composition);
    let startup_handle = runtime.handle().clone();
    let startup_weak = ui.as_weak();
    let startup_notification_monitor_started = Arc::clone(&notification_monitor_started);
    ui.on_startup_retry_requested(move || {
        start_startup(
            startup_handle.clone(),
            Arc::clone(&startup_state),
            startup_weak.clone(),
            Arc::clone(&startup_notification_monitor_started),
        );
    });

    let login_state = Arc::clone(&composition);
    let login_handle = runtime.handle().clone();
    let login_weak = ui.as_weak();
    ui.on_login_requested(move |organization, username, password| {
        if let Some(ui) = login_weak.upgrade() {
            ui.set_busy(true);
            ui.set_status("Looking up the organization and authenticating…".into());
        }

        let Some(composition) = current_composition(&login_state) else {
            if let Some(ui) = login_weak.upgrade() {
                ui.set_busy(false);
                ui.set_status("The secure workspace is not ready. Retry startup.".into());
            }
            return;
        };
        let weak = login_weak.clone();
        let organization = organization.to_string();
        let username = username.to_string();
        let password = password.to_string();
        login_handle.spawn(async move {
            let result = composition.login(&organization, &username, &password).await;
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    ui.set_busy(false);
                    ui.set_password("".into());
                    match result {
                        Ok(summary) => {
                            ui.set_authenticated(true);
                            ui.set_display_name(summary.username.into());
                            ui.set_organization_label(summary.organization_id.to_string().into());
                            ui.set_must_change_password(summary.must_change_password);
                            if summary.must_change_password {
                                ui.set_status("Your account requires a new password.".into());
                            } else {
                                ui.set_active_page("Overview".into());
                                ui.set_status("Signed in. Select a workspace module.".into());
                            }
                        }
                        Err(error) => {
                            let message = match error {
                                LoginFailure::OrganizationNotFound => "Organization not found.",
                                LoginFailure::InvalidOrganizationServer => {
                                    "The organization's server address is invalid."
                                }
                                LoginFailure::InvalidCredentials => "Invalid username or password.",
                                LoginFailure::Network => "Could not reach the server.",
                                LoginFailure::Server => {
                                    "Sign-in failed. Verify credentials and network connectivity."
                                }
                            };
                            ui.set_status(message.into());
                        }
                    }
                }
            });
        });
    });

    let change_state = Arc::clone(&composition);
    let change_handle = runtime.handle().clone();
    let change_weak = ui.as_weak();
    ui.on_change_password_requested(move |current_password, new_password| {
        if let Some(ui) = change_weak.upgrade() {
            ui.set_busy(true);
            ui.set_status("Changing password…".into());
        }

        let Some(composition) = current_composition(&change_state) else {
            if let Some(ui) = change_weak.upgrade() {
                ui.set_busy(false);
                ui.set_status("The secure workspace is not ready. Retry startup.".into());
            }
            return;
        };
        let weak = change_weak.clone();
        let current_password = current_password.to_string();
        let new_password = new_password.to_string();
        change_handle.spawn(async move {
            let result = composition
                .change_password(&current_password, &new_password)
                .await;
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    ui.set_busy(false);
                    ui.set_current_password("".into());
                    ui.set_new_password("".into());
                    match result {
                        Ok(()) => {
                            ui.set_authenticated(false);
                            ui.set_must_change_password(false);
                            ui.set_display_name("".into());
                            ui.set_organization_label("".into());
                            ui.set_status("Password changed. Sign in again.".into());
                        }
                        Err(error) => {
                            let message = match error {
                                PasswordFailure::CurrentPasswordIncorrect => {
                                    "The current password is incorrect."
                                }
                                PasswordFailure::WeakPassword => {
                                    "The new password must contain at least 12 characters."
                                }
                                PasswordFailure::PasswordUnchanged => {
                                    "The new password must be different from the current one."
                                }
                                PasswordFailure::SessionExpired => {
                                    "Sign in again to change your password."
                                }
                                PasswordFailure::Network => "Could not reach the server.",
                                PasswordFailure::Server => {
                                    "The password could not be changed. Try again."
                                }
                            };
                            ui.set_status(message.into());
                        }
                    }
                }
            });
        });
    });

    // Generic host bridge used by operational Slint screens. Responses carry
    // the caller's request ID so concurrent screen requests can be correlated.
    let command_state = Arc::clone(&composition);
    let command_handle = runtime.handle().clone();
    let command_weak = ui.as_weak();
    ui.on_command_requested(move |request_id, envelope_json| {
        let request_id = request_id.to_string();
        let envelope = match serde_json::from_str::<CommandEnvelope<serde_json::Value>>(
            envelope_json.as_str(),
        ) {
            Ok(envelope) => envelope,
            Err(error) => {
                send_adapter_response(
                    command_weak.clone(),
                    request_id,
                    Err(format!("invalid command envelope: {error}")),
                );
                return;
            }
        };
        let Some(composition) = current_composition(&command_state) else {
            send_adapter_response(
                command_weak.clone(),
                request_id,
                Err("the secure workspace is not initialized".to_string()),
            );
            return;
        };
        let adapter = DesktopCommandQueryAdapter::new(composition);
        let weak = command_weak.clone();
        command_handle.spawn(async move {
            let result = adapter.execute_command(envelope).await;
            send_adapter_response(weak, request_id, result);
        });
    });

    let query_state = Arc::clone(&composition);
    let query_handle = runtime.handle().clone();
    let query_weak = ui.as_weak();
    ui.on_query_requested(move |request_id, query_type, target_id| {
        let request_id = request_id.to_string();
        let query_type = query_type.to_string();
        let target_id = match desktop_views::parse_object_id_wire(target_id.as_str()) {
            Ok(target_id) => target_id,
            Err(error) => {
                send_adapter_response(
                    query_weak.clone(),
                    request_id,
                    Err(format!("invalid query target ID: {error}")),
                );
                return;
            }
        };
        let Some(composition) = current_composition(&query_state) else {
            send_adapter_response(
                query_weak.clone(),
                request_id,
                Err("the secure workspace is not initialized".to_string()),
            );
            return;
        };
        let adapter = DesktopCommandQueryAdapter::new(composition);
        let weak = query_weak.clone();
        query_handle.spawn(async move {
            let result = adapter.execute_query(query_type, target_id).await;
            send_adapter_response(weak, request_id, result);
        });
    });

    // S12 Missions and Tasks use typed host callbacks. The Slint layer sends
    // canonical 16-byte ObjectId JSON arrays and receives presentation fields;
    // it never parses adapter JSON or assembles command envelopes.

    let mission_query_state = Arc::clone(&composition);
    let mission_query_handle = runtime.handle().clone();
    let mission_query_weak = ui.as_weak();
    ui.on_mission_lookup_requested(move |raw_id| {
        let target_id = match desktop_views::parse_object_id_wire(raw_id.as_str()) {
            Ok(id) => id,
            Err(error) => {
                if let Some(ui) = mission_query_weak.upgrade() {
                    ui.set_mission_detail_visible(false);
                    ui.set_mission_detail_message(error.into());
                }
                return;
            }
        };
        if let Some(ui) = mission_query_weak.upgrade() {
            ui.set_busy(true);
            ui.set_mission_detail_message("Loading mission…".into());
        }
        let Some(composition) = current_composition(&mission_query_state) else {
            if let Some(ui) = mission_query_weak.upgrade() {
                ui.set_busy(false);
                ui.set_mission_detail_message("The secure workspace is not initialized.".into());
            }
            return;
        };
        let weak = mission_query_weak.clone();
        mission_query_handle.spawn(async move {
            let result = DesktopCommandQueryAdapter::new(composition)
                .execute_query("GetMission", target_id)
                .await
                .and_then(decode_loaded_aggregate);
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    ui.set_busy(false);
                    update_mission_view(&ui, result);
                }
            });
        });
    });

    let mission_create_state = Arc::clone(&composition);
    let mission_create_handle = runtime.handle().clone();
    let mission_create_weak = ui.as_weak();
    ui.on_mission_create_requested(move |name, description| {
        let name = name.to_string();
        let description = description.to_string();
        if name.trim().is_empty() {
            if let Some(ui) = mission_create_weak.upgrade() {
                ui.set_mission_detail_message("Mission name is required.".into());
            }
            return;
        }
        let Some(composition) = current_composition(&mission_create_state) else {
            if let Some(ui) = mission_create_weak.upgrade() {
                ui.set_mission_detail_message("The secure workspace is not initialized.".into());
            }
            return;
        };
        if let Some(ui) = mission_create_weak.upgrade() {
            ui.set_busy(true);
            ui.set_mission_detail_message("Creating mission…".into());
        }
        let weak = mission_create_weak.clone();
        mission_create_handle.spawn(async move {
            let result = async {
                let summary = composition
                    .current_summary()
                    .await
                    .ok_or_else(|| "an authenticated session is required".to_string())?;
                let payload = serde_json::json!({
                    "CreateMission": {
                        "name": name,
                        "description": if description.trim().is_empty() { Value::Null } else { Value::String(description) },
                        "owner_id": summary.user_id,
                    }
                });
                let envelope = desktop_views::command_envelope(
                    &summary,
                    composition.device_id(),
                    "CreateMission",
                    "mission",
                    ObjectId::new_random(),
                    0,
                    payload,
                );
                let adapter = DesktopCommandQueryAdapter::new(Arc::clone(&composition));
                let value = adapter.execute_command(envelope).await?;
                let id_value = value.get("mission_id").cloned()
                    .ok_or_else(|| "CreateMission response did not contain mission_id".to_string())?;
                let id: ObjectId = serde_json::from_value(id_value)
                    .map_err(|error| format!("invalid mission_id in response: {error}"))?;
                let loaded = adapter.execute_query("GetMission", id).await
                    .and_then(decode_loaded_aggregate)?;
                Ok::<_, String>((desktop_views::object_id_wire(id)?, loaded))
            }
            .await;
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    ui.set_busy(false);
                    match result {
                        Ok((id, loaded)) => {
                            ui.set_mission_id_input(id.into());
                            ui.set_mission_name_input("".into());
                            ui.set_mission_description_input("".into());
                            update_mission_view(&ui, Ok(loaded));
                        }
                        Err(error) => ui.set_mission_detail_message(format!("Mission creation failed: {error}").into()),
                    }
                }
            });
        });
    });

    let task_query_state = Arc::clone(&composition);
    let task_query_handle = runtime.handle().clone();
    let task_query_weak = ui.as_weak();
    let task_query_detail = Arc::clone(&task_detail_state);
    ui.on_task_lookup_requested(move |raw_id| {
        let target_id = match desktop_views::parse_object_id_wire(raw_id.as_str()) {
            Ok(id) => id,
            Err(error) => {
                if let Some(ui) = task_query_weak.upgrade() {
                    ui.set_task_detail_visible(false);
                    ui.set_task_detail_message(error.into());
                }
                return;
            }
        };
        if let Some(ui) = task_query_weak.upgrade() {
            ui.set_busy(true);
            ui.set_task_detail_message("Loading task…".into());
        }
        let Some(composition) = current_composition(&task_query_state) else {
            if let Some(ui) = task_query_weak.upgrade() {
                ui.set_busy(false);
                ui.set_task_detail_message("The secure workspace is not initialized.".into());
            }
            return;
        };
        let weak = task_query_weak.clone();
        let task_state = Arc::clone(&task_query_detail);
        task_query_handle.spawn(async move {
            let result = DesktopCommandQueryAdapter::new(composition)
                .execute_query("GetTask", target_id)
                .await
                .and_then(decode_loaded_aggregate);
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    ui.set_busy(false);
                    update_task_view(&ui, &task_state, target_id, result);
                }
            });
        });
    });

    let task_create_state = Arc::clone(&composition);
    let task_create_handle = runtime.handle().clone();
    let task_create_weak = ui.as_weak();
    let task_create_detail = Arc::clone(&task_detail_state);
    ui.on_task_create_requested(move |title, description, mission_id_raw| {
        let title = title.to_string();
        let description = description.to_string();
        let mission_id_raw = mission_id_raw.to_string();
        if title.trim().is_empty() {
            if let Some(ui) = task_create_weak.upgrade() {
                ui.set_task_detail_message("Task title is required.".into());
            }
            return;
        }
        let mission_id = if mission_id_raw.trim().is_empty() {
            Ok(ObjectId::new_random())
        } else {
            desktop_views::parse_object_id_wire(mission_id_raw.trim())
        };
        let mission_id = match mission_id {
            Ok(id) => id,
            Err(error) => {
                if let Some(ui) = task_create_weak.upgrade() {
                    ui.set_task_detail_message(format!("Invalid mission ID: {error}").into());
                }
                return;
            }
        };
        let Some(composition) = current_composition(&task_create_state) else {
            if let Some(ui) = task_create_weak.upgrade() {
                ui.set_task_detail_message("The secure workspace is not initialized.".into());
            }
            return;
        };
        if let Some(ui) = task_create_weak.upgrade() {
            ui.set_busy(true);
            ui.set_task_detail_message("Creating task…".into());
        }
        let weak = task_create_weak.clone();
        let detail_state = Arc::clone(&task_create_detail);
        task_create_handle.spawn(async move {
            let result = async {
                let summary = composition.current_summary().await
                    .ok_or_else(|| "an authenticated session is required".to_string())?;
                let payload = serde_json::json!({
                    "CreateTask": {
                        "mission_id": mission_id,
                        "title": title,
                        "description": if description.trim().is_empty() { Value::Null } else { Value::String(description) },
                        "owner_id": summary.user_id,
                    }
                });
                let envelope = desktop_views::command_envelope(
                    &summary,
                    composition.device_id(),
                    "CreateTask",
                    "task",
                    ObjectId::new_random(),
                    0,
                    payload,
                );
                let adapter = DesktopCommandQueryAdapter::new(Arc::clone(&composition));
                let value = adapter.execute_command(envelope).await?;
                let id_value = value.get("task_id").cloned()
                    .ok_or_else(|| "CreateTask response did not contain task_id".to_string())?;
                let id: ObjectId = serde_json::from_value(id_value)
                    .map_err(|error| format!("invalid task_id in response: {error}"))?;
                let loaded = adapter.execute_query("GetTask", id).await
                    .and_then(decode_loaded_aggregate)?;
                Ok::<_, String>((desktop_views::object_id_wire(id)?, id, loaded))
            }.await;
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    ui.set_busy(false);
                    match result {
                        Ok((wire_id, id, loaded)) => {
                            ui.set_task_id_input(wire_id.into());
                            ui.set_task_title_input("".into());
                            ui.set_task_description_input("".into());
                            update_task_view(&ui, &detail_state, id, Ok(loaded));
                        }
                        Err(error) => ui.set_task_detail_message(format!("Task creation failed: {error}").into()),
                    }
                }
            });
        });
    });

    let mark_ready_state = Arc::clone(&composition);
    let mark_ready_handle = runtime.handle().clone();
    let mark_ready_weak = ui.as_weak();
    let mark_ready_detail = Arc::clone(&task_detail_state);
    ui.on_task_mark_ready_requested(move || {
        let Some((target_id, expected_version)) = *mark_ready_detail
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
        else {
            if let Some(ui) = mark_ready_weak.upgrade() {
                ui.set_task_detail_message("Load a task before marking it ready.".into());
            }
            return;
        };
        let Some(composition) = current_composition(&mark_ready_state) else {
            if let Some(ui) = mark_ready_weak.upgrade() {
                ui.set_task_detail_message("The secure workspace is not initialized.".into());
            }
            return;
        };
        if let Some(ui) = mark_ready_weak.upgrade() {
            ui.set_busy(true);
            ui.set_task_detail_message("Marking task ready…".into());
        }
        let weak = mark_ready_weak.clone();
        let task_state = Arc::clone(&mark_ready_detail);
        mark_ready_handle.spawn(async move {
            let adapter = DesktopCommandQueryAdapter::new(Arc::clone(&composition));
            let result = async {
                let summary = composition
                    .current_summary()
                    .await
                    .ok_or_else(|| "an authenticated session is required".to_string())?;
                let payload = serde_json::json!({
                    "MarkReady": { "reason": "Marked ready from desktop shell" }
                });
                let envelope = desktop_views::command_envelope(
                    &summary,
                    composition.device_id(),
                    "MarkReady",
                    "task",
                    target_id,
                    expected_version,
                    payload,
                );
                adapter.execute_command(envelope).await?;
                adapter
                    .execute_query("GetTask", target_id)
                    .await
                    .and_then(decode_loaded_aggregate)
            }
            .await;
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    ui.set_busy(false);
                    match result {
                        Ok(view) => {
                            update_task_view(&ui, &task_state, target_id, Ok(view));
                            ui.set_task_detail_message("Task updated.".into());
                        }
                        Err(error) => ui.set_task_detail_message(
                            format!("Could not mark task ready: {error}").into(),
                        ),
                    }
                }
            });
        });
    });

    // S13 Approvals: only a task loaded by canonical ID and currently in
    // Submitted state is offered for review. The command carries the loaded
    // aggregate version and session-derived actor/device/organization.
    let approval_query_state = Arc::clone(&composition);
    let approval_query_handle = runtime.handle().clone();
    let approval_query_weak = ui.as_weak();
    let approval_query_detail = Arc::clone(&approval_detail_state);
    ui.on_approval_lookup_requested(move |raw_id| {
        let target_id = match desktop_views::parse_object_id_wire(raw_id.as_str()) {
            Ok(id) => id,
            Err(error) => {
                if let Some(ui) = approval_query_weak.upgrade() {
                    ui.set_approval_detail_visible(false);
                    ui.set_approval_detail_message(error.into());
                }
                return;
            }
        };
        if let Some(ui) = approval_query_weak.upgrade() {
            ui.set_busy(true);
            ui.set_approval_detail_message("Loading task for review…".into());
        }
        let Some(composition) = current_composition(&approval_query_state) else {
            if let Some(ui) = approval_query_weak.upgrade() {
                ui.set_busy(false);
                ui.set_approval_detail_message("The secure workspace is not initialized.".into());
            }
            return;
        };
        let weak = approval_query_weak.clone();
        let state = Arc::clone(&approval_query_detail);
        approval_query_handle.spawn(async move {
            let result = DesktopCommandQueryAdapter::new(composition)
                .execute_query("GetTask", target_id)
                .await
                .and_then(decode_loaded_aggregate);
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    ui.set_busy(false);
                    update_approval_view(&ui, &state, target_id, result);
                }
            });
        });
    });

    let approval_decision_state = Arc::clone(&composition);
    let approval_decision_handle = runtime.handle().clone();
    let approval_decision_weak = ui.as_weak();
    let approval_decision_detail = Arc::clone(&approval_detail_state);
    ui.on_approval_decision_requested(move |command_type, reason| {
        let command_type = command_type.to_string();
        let reason = reason.to_string();
        if command_type != "ApproveTask" && command_type != "RejectTask" {
            if let Some(ui) = approval_decision_weak.upgrade() {
                ui.set_approval_detail_message("Unsupported approval decision.".into());
            }
            return;
        }
        if command_type == "RejectTask" && reason.trim().is_empty() {
            if let Some(ui) = approval_decision_weak.upgrade() {
                ui.set_approval_detail_message("A rejection reason is required.".into());
            }
            return;
        }
        let Some((target_id, expected_version)) = *approval_decision_detail
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
        else {
            if let Some(ui) = approval_decision_weak.upgrade() {
                ui.set_approval_detail_message("Load a submitted task before reviewing it.".into());
            }
            return;
        };
        let Some(composition) = current_composition(&approval_decision_state) else {
            if let Some(ui) = approval_decision_weak.upgrade() {
                ui.set_approval_detail_message("The secure workspace is not initialized.".into());
            }
            return;
        };
        if let Some(ui) = approval_decision_weak.upgrade() {
            ui.set_busy(true);
            ui.set_approval_detail_message(
                if command_type == "ApproveTask" {
                    "Approving task…"
                } else {
                    "Rejecting task…"
                }
                .into(),
            );
        }
        let weak = approval_decision_weak.clone();
        let state = Arc::clone(&approval_decision_detail);
        approval_decision_handle.spawn(async move {
            let adapter = DesktopCommandQueryAdapter::new(Arc::clone(&composition));
            let result = async {
                let summary = composition
                    .current_summary()
                    .await
                    .ok_or_else(|| "an authenticated session is required".to_string())?;
                let payload = if command_type == "ApproveTask" {
                    serde_json::json!({ "ApproveTask": { "reason": reason.trim() } })
                } else {
                    serde_json::json!({ "RejectTask": { "reason": reason.trim() } })
                };
                let envelope = desktop_views::command_envelope(
                    &summary,
                    composition.device_id(),
                    &command_type,
                    "task",
                    target_id,
                    expected_version,
                    payload,
                );
                adapter.execute_command(envelope).await?;
                adapter
                    .execute_query("GetTask", target_id)
                    .await
                    .and_then(decode_loaded_aggregate)
            }
            .await;
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    ui.set_busy(false);
                    match result {
                        Ok(view) => {
                            update_approval_view(&ui, &state, target_id, Ok(view));
                            ui.set_approval_reason_input("".into());
                            ui.set_approval_detail_message(
                                "Decision recorded. Task refreshed.".into(),
                            );
                        }
                        Err(error) => {
                            ui.set_approval_detail_message(
                                format!("Could not record decision: {error}").into(),
                            );
                        }
                    }
                }
            });
        });
    });

    // S14 Notifications: the inbox is scoped to the authenticated session user.
    let notification_query_state = Arc::clone(&composition);
    let notification_query_handle = runtime.handle().clone();
    let notification_query_weak = ui.as_weak();
    ui.on_notification_refresh_requested(move || {
        let Some(composition) = current_composition(&notification_query_state) else {
            if let Some(ui) = notification_query_weak.upgrade() {
                ui.set_notification_message("Sign in to load notifications.".into());
            }
            return;
        };
        let weak = notification_query_weak.clone();
        notification_query_handle.spawn(async move {
            let result = async {
                let summary = composition
                    .current_summary()
                    .await
                    .ok_or_else(|| "no active session".to_string())?;
                let adapter = DesktopCommandQueryAdapter::new(composition);
                adapter
                    .execute_query("ListNotifications", summary.user_id)
                    .await
            }
            .await;
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    update_notification_inbox(&ui, result);
                }
            });
        });
    });

    let notification_ack_state = Arc::clone(&composition);
    let notification_ack_handle = runtime.handle().clone();
    let notification_ack_weak = ui.as_weak();
    ui.on_notification_acknowledge_requested(move |raw_id| {
        let target_id = match desktop_views::parse_object_id_wire(raw_id.as_str()) {
            Ok(id) => id,
            Err(error) => {
                if let Some(ui) = notification_ack_weak.upgrade() {
                    ui.set_notification_message(format!("Invalid notification ID: {error}").into());
                }
                return;
            }
        };
        let Some(composition) = current_composition(&notification_ack_state) else {
            if let Some(ui) = notification_ack_weak.upgrade() {
                ui.set_notification_message("Sign in to acknowledge notifications.".into());
            }
            return;
        };
        if let Some(ui) = notification_ack_weak.upgrade() {
            ui.set_busy(true);
            ui.set_notification_message("Acknowledging notification…".into());
        }
        let weak = notification_ack_weak.clone();
        notification_ack_handle.spawn(async move {
            let result = async {
                let summary = composition
                    .current_summary()
                    .await
                    .ok_or_else(|| "no active session".to_string())?;
                let adapter = DesktopCommandQueryAdapter::new(Arc::clone(&composition));
                let inbox = adapter
                    .execute_query("ListNotifications", summary.user_id)
                    .await?;
                let notifications = inbox
                    .pointer("/aggregate/notifications")
                    .and_then(Value::as_array)
                    .ok_or_else(|| "notification inbox has an invalid shape".to_string())?;
                let notification = notifications
                    .iter()
                    .find(|item| {
                        item.get("id")
                            .and_then(|id| serde_json::from_value::<ObjectId>(id.clone()).ok())
                            == Some(target_id)
                    })
                    .ok_or_else(|| {
                        "notification is not present in the active user's inbox".to_string()
                    })?;
                let version = notification
                    .get("version")
                    .and_then(Value::as_u64)
                    .ok_or_else(|| "notification version is missing".to_string())?;
                let lifecycle_epoch = notification
                    .get("lifecycle_epoch")
                    .and_then(Value::as_u64)
                    .ok_or_else(|| "notification lifecycle epoch is missing".to_string())?;
                let mut envelope = desktop_views::command_envelope(
                    &summary,
                    composition.device_id(),
                    "Acknowledge",
                    "notification",
                    target_id,
                    version,
                    serde_json::json!("Acknowledge"),
                );
                envelope.expected_lifecycle_epoch =
                    platform_kernel::LifecycleEpoch(lifecycle_epoch);
                adapter.execute_command(envelope).await?;
                adapter
                    .execute_query("ListNotifications", summary.user_id)
                    .await
            }
            .await;
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    ui.set_busy(false);
                    match result {
                        Ok(inbox) => {
                            update_notification_inbox(&ui, Ok(inbox));
                            ui.set_notification_message("Notification acknowledged.".into());
                        }
                        Err(error) => {
                            ui.set_notification_message(
                                format!("Could not acknowledge notification: {error}").into(),
                            );
                        }
                    }
                }
            });
        });
    });

    // EX-08: tenant-scoped local collection lists and conversation selection.
    let collection_state = Arc::clone(&composition);
    let collection_handle = runtime.handle().clone();
    let collection_weak = ui.as_weak();
    ui.on_collection_refresh_requested(move |kind| {
        let kind = kind.to_string();
        let Some(composition) = current_composition(&collection_state) else {
            if let Some(ui) = collection_weak.upgrade() {
                let message = text(Lang::En, "common.connectionLost").to_string();
                match kind.as_str() {
                    "mission" => ui.set_mission_list_text(message.into()),
                    "task" => ui.set_task_list_text(message.into()),
                    _ => ui.set_conversation_list_text(message.into()),
                }
            }
            return;
        };
        let weak = collection_weak.clone();
        let kind_for_result = kind.clone();
        collection_handle.spawn(async move {
            let result = async {
                let summary = composition
                    .current_summary()
                    .await
                    .ok_or_else(|| "no active session".to_string())?;
                let query = match kind.as_str() {
                    "mission" => "ListMissions",
                    "task" => "ListTasks",
                    "conversation" => "ListConversations",
                    other => return Err(format!("unsupported collection kind {other}")),
                };
                let adapter = DesktopCommandQueryAdapter::new(composition);
                adapter
                    .execute_query(query, summary.organization_id)
                    .await
            }
            .await;
            let _ = slint::invoke_from_event_loop(move || {
                let Some(ui) = weak.upgrade() else { return };
                match result {
                    Ok(value) => match kind_for_result.as_str() {
                        "mission" => {
                            let rows = desktop_views::mission_list_rows(&value);
                            let count = rows.len();
                            let items: Vec<MissionListItem> = rows
                                .into_iter()
                                .map(|row| MissionListItem {
                                    id: row.id.into(),
                                    title: row.title.into(),
                                    status: row.status.into(),
                                })
                                .collect();
                            ui.set_mission_items(ModelRc::new(VecModel::from(items)));
                            ui.set_mission_list_text(
                                format!("{count} missions loaded from the local replica.").into(),
                            );
                        }
                        "task" => {
                            let rows = desktop_views::task_list_rows(&value);
                            let count = rows.len();
                            let items: Vec<TaskListItem> = rows
                                .into_iter()
                                .map(|row| TaskListItem {
                                    id: row.id.into(),
                                    title: row.title.into(),
                                    status: row.status.into(),
                                })
                                .collect();
                            ui.set_task_items(ModelRc::new(VecModel::from(items)));
                            ui.set_task_list_text(
                                format!("{count} tasks loaded from the local replica.").into(),
                            );
                        }
                        _ => {
                            let rows = desktop_views::conversation_list_rows(&value);
                            let count = rows.len();
                            let items: Vec<ConversationListItem> = rows
                                .into_iter()
                                .map(|row| ConversationListItem {
                                    id: row.id.into(),
                                    conversation_type: row.conversation_type.into(),
                                    status: row.status.into(),
                                })
                                .collect();
                            ui.set_conversation_items(ModelRc::new(VecModel::from(items)));
                            ui.set_conversation_list_text(
                                format!("{count} conversations loaded from the local replica.")
                                    .into(),
                            );
                        }
                    },
                    Err(error) => {
                        let message = format!("Could not load collection: {error}");
                        match kind_for_result.as_str() {
                            "mission" => ui.set_mission_list_text(message.into()),
                            "task" => ui.set_task_list_text(message.into()),
                            _ => ui.set_conversation_list_text(message.into()),
                        }
                    }
                }
            });
        });
    });

    let conversation_state = Arc::clone(&composition);
    let conversation_handle = runtime.handle().clone();
    let conversation_weak = ui.as_weak();
    ui.on_conversation_select_requested(move |raw_id| {
        let selected_id = match desktop_views::parse_object_id_wire(raw_id.as_str()) {
            Ok(id) => id,
            Err(error) => {
                if let Some(ui) = conversation_weak.upgrade() {
                    ui.set_message_list_text(format!("Invalid conversation ID: {error}").into());
                }
                return;
            }
        };
        if let Some(ui) = conversation_weak.upgrade() {
            ui.set_messaging_conversation_id(raw_id.into());
            ui.set_selected_conversation_id(raw_id.into());
            ui.set_message_list_text("Loading messages…".into());
        }
        let Some(composition) = current_composition(&conversation_state) else {
            if let Some(ui) = conversation_weak.upgrade() {
                ui.set_message_list_text("The secure workspace is not initialized.".into());
            }
            return;
        };
        let weak = conversation_weak.clone();
        conversation_handle.spawn(async move {
            let result = async {
                let summary = composition
                    .current_summary()
                    .await
                    .ok_or_else(|| "no active session".to_string())?;
                let adapter = DesktopCommandQueryAdapter::new(composition);
                adapter
                    .execute_query("ListMessages", summary.organization_id)
                    .await
            }
            .await;
            let _ = slint::invoke_from_event_loop(move || {
                let Some(ui) = weak.upgrade() else { return };
                match result {
                    Ok(value) => {
                        let rendered =
                            desktop_views::conversation_message_text(&value, selected_id);
                        if rendered.is_empty() {
                            ui.set_message_list_text(
                                "No messages found for this conversation in the local replica."
                                    .into(),
                            );
                        } else {
                            ui.set_message_list_text(rendered.into());
                        }
                    }
                    Err(error) => {
                        ui.set_message_list_text(
                            format!("Could not load messages: {error}").into(),
                        );
                    }
                }
            });
        });
    });

    let file_action_state = Arc::clone(&composition);
    let file_action_handle = runtime.handle().clone();
    let file_action_weak = ui.as_weak();
    ui.on_file_action_requested(move |action, first, second| {
        let action = action.to_string();
        let first = first.to_string();
        let second = second.to_string();
        let Some(composition) = current_composition(&file_action_state) else {
            if let Some(ui) = file_action_weak.upgrade() {
                ui.set_file_message("Sign in to manage file assets.".into());
            }
            return;
        };
        if let Some(ui) = file_action_weak.upgrade() {
            ui.set_busy(true);
            ui.set_file_message("Working with the file asset…".into());
        }
        let weak = file_action_weak.clone();
        file_action_handle.spawn(async move {
            let result = run_file_action(composition, &action, &first, &second).await;
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    ui.set_busy(false);
                    match result {
                        Ok(message) if action == "lookup-file" => {
                            ui.set_file_asset_detail_text(message.into());
                            ui.set_file_message("File asset loaded.".into());
                        }
                        Ok(message) => ui.set_file_message(message.into()),
                        Err(error) => {
                            ui.set_file_message(format!("File operation failed: {error}").into());
                        }
                    }
                }
            });
        });
    });

    // S16 Messaging and Connections: every operation uses the registered
    // aggregate queries and session-bound command adapter. No list query is invented.
    let messaging_state = Arc::clone(&composition);
    let messaging_handle = runtime.handle().clone();
    let messaging_weak = ui.as_weak();
    ui.on_messaging_action_requested(move |action, first, second, third| {
        let action = action.to_string();
        let first = first.to_string();
        let second = second.to_string();
        let third = third.to_string();
        let Some(composition) = current_composition(&messaging_state) else {
            if let Some(ui) = messaging_weak.upgrade() {
                ui.set_messaging_action_result("Sign in to use Messaging and Connections.".into());
            }
            return;
        };
        if let Some(ui) = messaging_weak.upgrade() {
            ui.set_busy(true);
            ui.set_messaging_action_result("Working…".into());
        }
        let weak = messaging_weak.clone();
        messaging_handle.spawn(async move {
            let result = run_messaging_action(composition, &action, &first, &second, &third).await;
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    ui.set_busy(false);
                    ui.set_messaging_action_result(match result {
                        Ok(message) => message.into(),
                        Err(error) => format!("Operation failed: {error}").into(),
                    });
                }
            });
        });
    });

    // S15 Files: native dialogs are the only source of local paths. The
    // coordinator remains the transport boundary; the UI cannot choose a route.
    let file_upload_state = Arc::clone(&composition);
    let file_upload_handle = runtime.handle().clone();
    let file_upload_weak = ui.as_weak();
    ui.on_file_upload_picker_requested(move || {
        if let Some(ui) = file_upload_weak.upgrade() {
            ui.set_busy(true);
            ui.set_file_message("Choose a local file to upload (maximum 100 MiB)…".into());
        }
        let weak = file_upload_weak.clone();
        let state = Arc::clone(&file_upload_state);
        let Some(origin) = current_composition(&state) else {
            if let Some(ui) = weak.upgrade() {
                ui.set_busy(false);
                ui.set_file_message("The secure workspace is not initialized.".into());
            }
            return;
        };
        file_upload_handle.spawn(async move {
            let Some(generation) = origin.session.current_generation().await else {
                return;
            };
            let selected = tokio::task::spawn_blocking(|| rfd::FileDialog::new().pick_file())
                .await
                .map_err(|error| format!("file picker failed: {error}"));
            let result = match selected {
                Ok(Some(path)) => {
                    if origin.session.is_generation_current(generation).await {
                        let adapter = DesktopCommandQueryAdapter::new(Arc::clone(&origin));
                        adapter.upload_file(&path).await.map(Some)
                    } else {
                        Err("the session changed while the file picker was open".to_string())
                    }
                }
                Ok(None) => Ok(None),
                Err(error) => Err(error),
            };
            let authority = Arc::clone(&origin.session);
            invoke_session_publication(weak, authority.clone(), authority.publication_witness(generation), move |ui| {
                    ui.set_busy(false);
                    match result {
                        Ok(Some(outcome)) => {
                            let asset_id = serde_json::to_string(&outcome.file_asset_id)
                                .unwrap_or_default();
                            ui.set_file_asset_id_input(asset_id.clone().into());
                            ui.set_file_content_hash_input(outcome.content_hash.clone().into());
                            ui.set_file_message(
                                format!(
                                    "Uploaded {} bytes. File asset ID (16-byte JSON array): {}. Content hash: {}",
                                    outcome.size_bytes, asset_id, outcome.content_hash
                                )
                                .into(),
                            );
                        }
                        Ok(None) => ui.set_file_message("Upload cancelled.".into()),
                        Err(error) => {
                            ui.set_file_message(format!("Upload failed: {error}").into());
                        }
                    }
            });
        });
    });

    let file_download_state = Arc::clone(&composition);
    let file_download_handle = runtime.handle().clone();
    let file_download_weak = ui.as_weak();
    ui.on_file_download_picker_requested(move |file_asset_id, content_hash| {
        let file_asset_id = match desktop_views::parse_object_id_wire(&file_asset_id) {
            Ok(id) => id,
            Err(error) => {
                if let Some(ui) = file_download_weak.upgrade() {
                    ui.set_file_message(format!("Enter a valid file asset ID: {error}").into());
                }
                return;
            }
        };
        let content_hash = content_hash.to_string();
        if content_hash.trim().is_empty() {
            if let Some(ui) = file_download_weak.upgrade() {
                ui.set_file_message("Enter a content hash first.".into());
            }
            return;
        }
        if let Some(ui) = file_download_weak.upgrade() {
            ui.set_busy(true);
            ui.set_file_message("Choose a new destination for the download…".into());
        }
        let weak = file_download_weak.clone();
        let state = Arc::clone(&file_download_state);
        let Some(origin) = current_composition(&state) else {
            if let Some(ui) = weak.upgrade() {
                ui.set_busy(false);
                ui.set_file_message("The secure workspace is not initialized.".into());
            }
            return;
        };
        file_download_handle.spawn(async move {
            let Some(generation) = origin.session.current_generation().await else {
                return;
            };
            let selected = tokio::task::spawn_blocking(|| rfd::FileDialog::new().save_file())
                .await
                .map_err(|error| format!("save dialog failed: {error}"));
            let result = match selected {
                Ok(Some(path)) => {
                    if origin.session.is_generation_current(generation).await {
                        let adapter = DesktopCommandQueryAdapter::new(Arc::clone(&origin));
                        adapter
                            .download_file(file_asset_id, &content_hash, &path)
                            .await
                            .map(|bytes| format!("Downloaded {bytes} bytes to {}.", path.display()))
                    } else {
                        Err("the session changed while the save dialog was open".to_string())
                    }
                }
                Ok(None) => Ok("Download cancelled.".to_string()),
                Err(error) => Err(error),
            };
            let authority = Arc::clone(&origin.session);
            invoke_session_publication(
                weak,
                authority.clone(),
                authority.publication_witness(generation),
                move |ui| {
                    ui.set_busy(false);
                    ui.set_file_message(match result {
                        Ok(message) => message.into(),
                        Err(error) => format!("Download failed: {error}").into(),
                    });
                },
            );
        });
    });

    let logout_state = Arc::clone(&composition);
    let logout_task_detail = Arc::clone(&task_detail_state);
    let logout_handle = runtime.handle().clone();
    let logout_weak = ui.as_weak();
    ui.on_logout_requested(move || {
        *logout_task_detail
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        if let Some(ui) = logout_weak.upgrade() {
            ui.set_busy(true);
            ui.set_status("Signing out…".into());
        }
        let Some(composition) = current_composition(&logout_state) else {
            if let Some(ui) = logout_weak.upgrade() {
                ui.set_busy(false);
                ui.set_authenticated(false);
            }
            return;
        };
        let weak = logout_weak.clone();
        logout_handle.spawn(async move {
            composition.logout().await;
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    reset_session_ui(&ui);
                    ui.set_status("Signed out.".into());
                }
            });
        });
    });

    start_sync_monitor(
        runtime.handle().clone(),
        Arc::clone(&composition),
        ui.as_weak(),
    );
    start_startup(
        runtime.handle().clone(),
        Arc::clone(&composition),
        ui.as_weak(),
        Arc::clone(&notification_monitor_started),
    );

    ui.run()?;
    Ok(())
}

#[cfg(test)]
mod messaging_authority_tests {
    use super::{ensure_parent_supergroup_membership, ObjectId};

    #[test]
    fn subteam_membership_is_derived_from_the_parent_aggregate() {
        let member = ObjectId([1; 16]);
        let non_member = ObjectId([2; 16]);
        let parent = serde_json::json!({
            "conversation_type": "Supergroup",
            "members": [member]
        });

        assert!(ensure_parent_supergroup_membership(&parent, member).is_ok());
        assert!(ensure_parent_supergroup_membership(&parent, non_member).is_err());

        let wrong_parent_type = serde_json::json!({
            "conversation_type": "Channel",
            "members": [member]
        });
        assert!(ensure_parent_supergroup_membership(&wrong_parent_type, member).is_err());
    }
}
