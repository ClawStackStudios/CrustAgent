//! Wire types for `Gephyros` (Corpus Callosum bridge contract).
//!
//! **Producer invariant:** Callers populating `payload` or `context_snapshot`
//! MUST redact secrets and bound string length (e.g. via `compass::truncate_redacted`).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrecisionWeight {
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OriginAgent {
    Harness,
    Compass,
    Dreamer,
    Forgetter,
    BlindAuditor,
    Gate,
}

impl OriginAgent {
    /// Precision-weighting tie-breaker:
    /// tool/policy receipts (`Harness`, `Gate`, `BlindAuditor`) = `High`;
    /// offline/distilled summaries (`Dreamer`, `Forgetter`) = `Medium`;
    /// discriminative sidecar hints (`Compass`) = `Low`.
    pub fn precision_weight(self) -> PrecisionWeight {
        match self {
            Self::Harness | Self::Gate | Self::BlindAuditor => PrecisionWeight::High,
            Self::Dreamer | Self::Forgetter => PrecisionWeight::Medium,
            Self::Compass => PrecisionWeight::Low,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignalType {
    Observation,
    Hypothesis,
    Alert,
    NoSignal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionIntent {
    Inform,
    Hold,
    Veto,
    Escalate,
    Ignore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelayLane {
    FastInterrupt,
    SlowDrain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CollapseTrigger {
    LogStoppedUpdating,
    HumanShapeAbsent,
    OutputEchoingPrior,
    ReasoningWithoutTools,
    HighConfidenceEmptyUnverified,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallosalSignal {
    pub origin_agent: OriginAgent,
    pub signal_type: SignalType,
    pub action_intent: ActionIntent,
    pub lane: RelayLane,
    /// Completeness score in `0.0..=1.0` (`f64` to match `compass.rs` / `decisions.rs`).
    pub completeness: f64,
    /// Confidence score in `0.0..=1.0` (`f64` to match `compass.rs` / `decisions.rs`).
    pub confidence: f64,
    /// Minimal shared anchor preventing post-hoc causal fabrication.
    pub context_snapshot: Option<String>,
    pub degradation_reason: Option<String>,
    pub topic: String,
    pub payload: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeliveredPosture {
    /// Segregated body veto from `OriginAgent::Gate`; never downgraded.
    HardVeto { reason: String, payload: String },
    /// Explicit absence — never collapsed into approval/`Aligned`.
    NoSignalHonest { agent: OriginAgent, topic: String },
    /// Incomplete, low-confidence, or non-finite score wrapped as hypothesis.
    Hypothesis { reason: String, payload: String },
    /// External signal lacking a non-blank anchor; forbids causal narration.
    FlagWithoutCausalStory { origin: OriginAgent, payload: String },
    /// Explicit pause/inhibition without silently passing through.
    Hold {
        origin: OriginAgent,
        lane: RelayLane,
        payload: String,
    },
    /// Ignored signal; structurally un-injectable into `EphemeralNudge`.
    Suppressed,
    /// Sustained unresolved conflict crossing `threshold`.
    EscalateConflict {
        topic: String,
        count: u32,
        positions: Vec<String>,
    },
    /// Complete, confident, contextualized relay.
    SilentRelay {
        lane: RelayLane,
        intent: ActionIntent,
        precision: PrecisionWeight,
        payload: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnHealthObservation {
    pub log_updated_recently: bool,
    pub human_shape_present: bool,
    pub output_echoes_prior: bool,
    pub reasoning_turns_without_tools: u32,
    pub high_confidence_empty_unverified: bool,
}

impl Default for TurnHealthObservation {
    /// Healthy baseline so an empty observation never fires false collapse nudges.
    fn default() -> Self {
        Self {
            log_updated_recently: true,
            human_shape_present: true,
            output_echoes_prior: false,
            reasoning_turns_without_tools: 0,
            high_confidence_empty_unverified: false,
        }
    }
}
