//! Typed view-model helpers for the Desktop Missions and Tasks screens.
//!
//! The Slint layer receives display fields and sends typed callback arguments;
//! it does not parse adapter JSON or construct command-envelope JSON.

use platform_contracts::CommandEnvelope;
use platform_kernel::{
    ActorContext, AuthorityEpoch, AuthorityProof, AuthorityScope, CommandId, CorrelationId,
    DomainObjectRef, LifecycleEpoch, ObjectId, ObjectVersion, OperationId, ProofType,
    SchemaVersion, Timestamp, VectorClock,
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
pub struct LoadedAggregateView {
    pub aggregate: Value,
    pub version: u64,
    pub lifecycle_epoch: u64,
    pub authority_epoch: u64,
}

pub fn parse_object_id_wire(raw: &str) -> Result<ObjectId, String> {
    serde_json::from_str::<ObjectId>(raw)
        .map_err(|error| format!("ID must be a JSON array containing exactly 16 bytes: {error}"))
}

pub fn object_id_wire(id: ObjectId) -> Result<String, String> {
    serde_json::to_string(&id).map_err(|error| format!("serializing object ID: {error}"))
}

pub fn command_envelope(
    summary: &desktop_session::session_authority::SessionSummary,
    device_id: ObjectId,
    command_type: &str,
    target_type: &str,
    target_id: ObjectId,
    expected_version: u64,
    payload: Value,
) -> CommandEnvelope<Value> {
    let organization_id = summary.organization_id;
    CommandEnvelope {
        command_id: CommandId::new_random(),
        operation_id: OperationId::new_random(),
        command_type: command_type.to_string(),
        schema_version: SchemaVersion::new("1.0.0"),
        target: DomainObjectRef {
            id: target_id,
            r#type: target_type.to_string(),
            organization_id,
        },
        expected_version: ObjectVersion(expected_version),
        expected_lifecycle_epoch: LifecycleEpoch(0),
        expected_authority_epoch: AuthorityEpoch(0),
        actor: ActorContext {
            user_id: summary.user_id,
            device_id,
            organization_id,
        },
        authority_proof: AuthorityProof {
            proof_type: ProofType::Jwt,
            scope: AuthorityScope {
                organization_id,
                object_type: target_type.to_string(),
                object_id: None,
                command_types: vec![command_type.to_string()],
                delegation_depth: 0,
            },
            issued_at: Timestamp::from_nanos(0),
            expires_at: Timestamp::from_nanos(9_007_199_254_740_991),
            signature: None,
        },
        issued_at: Timestamp::now(),
        vector_clock: VectorClock::new(),
        correlation_id: CorrelationId::new_random(),
        causation_id: None,
        payload,
    }
}

pub fn aggregate_string(aggregate: &Value, key: &str, fallback: &str) -> String {
    aggregate
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .unwrap_or(fallback)
        .to_string()
}

pub fn aggregate_optional_string(aggregate: &Value, key: &str) -> String {
    aggregate
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn aggregate_id_wire(item: &Value) -> String {
    item.get("id")
        .and_then(|id| serde_json::to_string(id).ok())
        .unwrap_or_default()
}

fn list_rows<'a>(response: &'a Value, field: &str) -> &'a [Value] {
    response
        .pointer(&format!("/aggregate/{field}"))
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissionListRow {
    pub id: String,
    pub title: String,
    pub status: String,
}

pub fn mission_list_rows(response: &Value) -> Vec<MissionListRow> {
    list_rows(response, "missions")
        .iter()
        .map(|item| MissionListRow {
            id: aggregate_id_wire(item),
            title: aggregate_string(item, "name", "(unnamed)"),
            status: aggregate_string(item, "status", "Unknown"),
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskListRow {
    pub id: String,
    pub title: String,
    pub status: String,
}

pub fn task_list_rows(response: &Value) -> Vec<TaskListRow> {
    list_rows(response, "tasks")
        .iter()
        .map(|item| TaskListRow {
            id: aggregate_id_wire(item),
            title: aggregate_string(item, "title", "(untitled)"),
            status: aggregate_string(item, "status", "Unknown"),
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversationListRow {
    pub id: String,
    pub conversation_type: String,
    pub status: String,
}

pub fn conversation_list_rows(response: &Value) -> Vec<ConversationListRow> {
    list_rows(response, "conversations")
        .iter()
        .map(|item| ConversationListRow {
            id: aggregate_id_wire(item),
            conversation_type: aggregate_string(item, "conversation_type", "Unknown"),
            status: aggregate_string(item, "status", "Unknown"),
        })
        .collect()
}

/// Projects messages in one selected conversation from a `ListMessages`
/// response. Messages from other conversations or malformed conversation IDs
/// are excluded rather than shown in the wrong thread.
pub fn conversation_message_text(response: &Value, conversation_id: ObjectId) -> String {
    list_rows(response, "messages")
        .iter()
        .filter(|message| {
            message
                .get("conversation_id")
                .cloned()
                .and_then(|id| serde_json::from_value::<ObjectId>(id).ok())
                == Some(conversation_id)
        })
        .map(|message| {
            let status = aggregate_string(message, "status", "unknown");
            let body = aggregate_optional_string(message, "body");
            let id = message
                .get("id")
                .and_then(|id| serde_json::to_string(id).ok())
                .unwrap_or_else(|| "(missing ID)".to_string());
            format!("{status} — {body}\nID: {id}")
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collection_rows_project_existing_aggregate_fields() {
        let mission_id = ObjectId([1; 16]);
        let mission_response = serde_json::json!({
            "aggregate": {
                "missions": [{
                    "id": mission_id,
                    "name": "Inspect bridge",
                    "status": "Ready",
                }]
            }
        });
        let missions = mission_list_rows(&mission_response);
        assert_eq!(missions.len(), 1);
        assert_eq!(missions[0].title, "Inspect bridge");
        assert_eq!(missions[0].status, "Ready");
        assert_eq!(
            parse_object_id_wire(&missions[0].id).expect("wire id"),
            mission_id
        );

        let task_response = serde_json::json!({
            "aggregate": {
                "tasks": [{
                    "id": ObjectId([2; 16]),
                    "title": "Check bearings",
                    "status": "Draft",
                }]
            }
        });
        let tasks = task_list_rows(&task_response);
        assert_eq!(tasks[0].title, "Check bearings");
        assert_eq!(tasks[0].status, "Draft");

        let conversation_response = serde_json::json!({
            "aggregate": {
                "conversations": [{
                    "id": ObjectId([3; 16]),
                    "conversation_type": "Channel",
                    "status": "Active",
                }]
            }
        });
        let conversations = conversation_list_rows(&conversation_response);
        assert_eq!(conversations[0].conversation_type, "Channel");
        assert_eq!(conversations[0].status, "Active");
    }

    #[test]
    fn message_projection_keeps_only_the_selected_conversation() {
        let selected = ObjectId([4; 16]);
        let other = ObjectId([5; 16]);
        let message_id = ObjectId([6; 16]);
        let response = serde_json::json!({
            "aggregate": {
                "messages": [
                    {
                        "id": message_id,
                        "conversation_id": selected,
                        "body": "hello",
                        "status": "Posted",
                    },
                    {
                        "id": ObjectId([7; 16]),
                        "conversation_id": other,
                        "body": "other thread",
                        "status": "Posted",
                    }
                ]
            }
        });
        let rendered = conversation_message_text(&response, selected);
        assert!(rendered.contains("hello"));
        assert!(!rendered.contains("other thread"));
        assert!(rendered.contains(&serde_json::to_string(&message_id).unwrap()));
        assert_eq!(conversation_message_text(&response, ObjectId([8; 16])), "");
    }
}
