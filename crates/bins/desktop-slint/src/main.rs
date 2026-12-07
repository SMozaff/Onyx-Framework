//! ONYX Desktop Slint host.
//!
//! The native shell owns startup, session restoration, authentication, and
//! the session-bound command/query adapter. Secrets remain in Rust and the
//! platform keyring; Slint receives presentation-only state.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use adapter::DesktopCommandQueryAdapter;
use composition::{LoginFailure, PasswordFailure, SlintComposition};
use platform_contracts::CommandEnvelope;
use platform_kernel::ObjectId;

pub mod adapter;
pub mod composition;
pub mod device;

slint::include_modules!();

type SharedComposition = Arc<Mutex<Option<Arc<SlintComposition>>>>;

fn current_composition(state: &SharedComposition) -> Option<Arc<SlintComposition>> {
    state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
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
) {
    if let Some(ui) = weak.upgrade() {
        ui.set_startup_message("Preparing the secure ONYX workspace…".into());
        ui.set_startup_error("".into());
    }

    handle.spawn(async move {
        match SlintComposition::open().await {
            Ok(composition) => {
                let summary = composition.current_summary().await;
                *state
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) =
                    Some(composition);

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
            let adapter = DesktopCommandQueryAdapter::new(composition);
            if let Ok(status) = adapter.get_sync_status().await {
                let status_text = if status.online {
                    "Connected".to_string()
                } else {
                    "Disconnected".to_string()
                };
                let pending = status.pending_outbox_count.to_string();
                let conflicts = status.open_conflict_count.to_string();
                let weak = weak.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        ui.set_sync_status_text(status_text.into());
                        ui.set_sync_pending_count(pending.into());
                        ui.set_sync_conflict_count(conflicts.into());
                    }
                });
            }
            // A transient failure intentionally retains the last good snapshot.
        }
    });
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let ui = DesktopWindow::new()?;
    if let Some(label) = option_env!("ONYX_TEST_BUILD_LABEL") {
        ui.set_build_label(format!(" — {label}").into());
    }

    let composition: SharedComposition = Arc::new(Mutex::new(None));

    let startup_state = Arc::clone(&composition);
    let startup_handle = runtime.handle().clone();
    let startup_weak = ui.as_weak();
    ui.on_startup_retry_requested(move || {
        start_startup(
            startup_handle.clone(),
            Arc::clone(&startup_state),
            startup_weak.clone(),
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
                            ui.set_organization_label(
                                summary.organization_id.to_string().into(),
                            );
                            ui.set_must_change_password(summary.must_change_password);
                            if summary.must_change_password {
                                ui.set_status("Your account requires a new password.".into());
                            } else {
                                ui.set_active_page("Overview".into());
                                ui.set_status(
                                    "Signed in. Select a workspace module.".into(),
                                );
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
        let target_id = match ObjectId::from_uuid_str(target_id.as_str()) {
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

    let logout_state = Arc::clone(&composition);
    let logout_handle = runtime.handle().clone();
    let logout_weak = ui.as_weak();
    ui.on_logout_requested(move || {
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
    );

    ui.run()?;
    Ok(())
}
