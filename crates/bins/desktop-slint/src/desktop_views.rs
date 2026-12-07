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
