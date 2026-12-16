//! Shared agent control reports and local handoff checkpoints.

use super::primitives::Blake3Hash;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const SCHEMA: &str = "control.v0";
pub const HANDOFF_SCHEMA: &str = "handoff.v0";
pub const JSON_SCHEMA: &str = include_str!("../../schemas/control.v0.schema.json");

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Control {
    pub schema: ControlSchema,
    pub view: View,
    pub run_id: Blake3Hash,
    pub state: State,
    pub verdict: String,
    pub boundary: Boundary,
    pub answer: BTreeMap<String, Value>,
    pub coverage: BTreeMap<String, String>,
    pub unknowns: Vec<Unknown>,
    pub budget: Budget,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delta: Option<Delta>,
    pub next_actions: Vec<NextAction>,
    pub refs: Refs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControlSchema {
    #[serde(rename = "control.v0")]
    V0,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum View {
    #[default]
    Brief,
    Delta,
    Frontier,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Clean,
    Negative,
    Refused,
    /// Admissible execution results exist and at least one unit remains unresolved.
    /// This is neither a clean result, a negative finding, nor a refusal.
    Partial,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Boundary {
    pub enforcement: String,
    pub twin_mode: String,
    pub attestation_mode: String,
    pub local_reads: String,
    pub violations: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unknown {
    pub id: String,
    pub message: String,
    pub can_change_answer: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budget {
    pub consumed: BTreeMap<String, u64>,
    pub remaining: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Delta {
    pub prev_ref: Blake3Hash,
    pub resolved: Vec<String>,
    pub new_regressions: Vec<Unknown>,
    pub coverage_delta: BTreeMap<String, Option<String>>,
    pub budget_delta: BTreeMap<String, i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NextAction {
    pub action_id: String,
    pub effect_class: EffectClass,
    pub reason: String,
    pub closes_unknowns: Vec<String>,
    pub authority_delta: Vec<String>,
    pub cost_bound: BTreeMap<String, u64>,
    pub invocation: Invocation,
    pub command: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectClass {
    PureRead,
    TwinExec,
    BrokerExec,
    LocalWrite,
    ExternalIo,
    IrreversiblePromote,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Invocation {
    pub bin: String,
    pub argv: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Refs {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub artifacts: BTreeMap<String, Blake3Hash>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inquiry: Option<Blake3Hash>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<Blake3Hash>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ledger: Option<Blake3Hash>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handoff: Option<Blake3Hash>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frontier_cursor: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HandoffSchema {
    #[serde(rename = "handoff.v0")]
    V0,
}

/// A local checkpoint. Input locators must be re-hashed before resuming.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Handoff {
    pub schema: HandoffSchema,
    pub control: Control,
    pub inputs: BTreeMap<String, Blake3Hash>,
    pub previous: Option<Blake3Hash>,
}
