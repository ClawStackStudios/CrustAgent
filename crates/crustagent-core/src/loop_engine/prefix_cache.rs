use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

use crate::brain::history::HistoryEntry;
use crate::brain::types::{PermissionMode, SessionMode, WorkspaceArtifactSummary};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrefixEpochKey {
    pub conversation_id: String,
    pub checkpoint_id: Option<String>,
    pub model_id: String,
    pub permission_mode: PermissionMode,
    pub session_mode: SessionMode,
    pub plan_locked: bool,
    pub core_files_fingerprint: String,
}

#[derive(Debug, Clone)]
pub struct FrozenPrefixSnapshot {
    pub promoted_txt: String,
    pub story_txt: String,
    pub memory_index: String,
    pub recent_sessions: Vec<HistoryEntry>,
    pub recent_workspace_artifacts: Vec<WorkspaceArtifactSummary>,
}

#[derive(Debug, Clone)]
struct ConversationEpochEntry {
    key: PrefixEpochKey,
    snapshot: FrozenPrefixSnapshot,
    last_sent_orbit_hash: Option<u64>,
    last_sent_artifacts_hash: Option<u64>,
    seen_truncation_sigs: HashSet<String>,
}

/// Per-conversation KV-cache epoch store: freezes `messages[0]` session-start blocks until
/// compaction (`checkpoint_id`), mode/model, or global core files change, and tracks
/// Open WebUI-style delta hashes so unchanged live session state is never re-emitted.
#[derive(Debug, Default)]
pub struct ConversationContextCache {
    by_conv: HashMap<String, ConversationEpochEntry>,
}

pub fn hash_str(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

impl ConversationContextCache {
    pub fn get_if_matching(&self, key: &PrefixEpochKey) -> Option<FrozenPrefixSnapshot> {
        let entry = self.by_conv.get(&key.conversation_id)?;
        if &entry.key == key {
            Some(entry.snapshot.clone())
        } else {
            None
        }
    }

    pub fn store_epoch(&mut self, key: PrefixEpochKey, snapshot: FrozenPrefixSnapshot) {
        let conv_id = key.conversation_id.clone();
        self.by_conv.insert(
            conv_id,
            ConversationEpochEntry {
                key,
                snapshot,
                last_sent_orbit_hash: None,
                last_sent_artifacts_hash: None,
                seen_truncation_sigs: HashSet::new(),
            },
        );
    }

    /// Returns `true` only if `orbit_rendered` is non-empty and differs from the last emitted
    /// orbit in this epoch (resets automatically on compaction or epoch refresh).
    pub fn check_and_mark_orbit(&mut self, conv_id: &str, orbit_rendered: &str) -> bool {
        let trimmed = orbit_rendered.trim();
        if trimmed.is_empty() {
            return false;
        }
        let h = hash_str(trimmed);
        let Some(entry) = self.by_conv.get_mut(conv_id) else {
            return true;
        };
        if entry.last_sent_orbit_hash == Some(h) {
            return false;
        }
        entry.last_sent_orbit_hash = Some(h);
        true
    }

    /// Returns `true` only if `artifacts_sig` is non-empty and differs from the last emitted
    /// active-artifacts list in this epoch.
    pub fn check_and_mark_artifacts(&mut self, conv_id: &str, artifacts_sig: &str) -> bool {
        let trimmed = artifacts_sig.trim();
        if trimmed.is_empty() {
            return false;
        }
        let h = hash_str(trimmed);
        let Some(entry) = self.by_conv.get_mut(conv_id) else {
            return true;
        };
        if entry.last_sent_artifacts_hash == Some(h) {
            return false;
        }
        entry.last_sent_artifacts_hash = Some(h);
        true
    }

    /// Deduplicates global core-file truncation notices across turns in the same epoch.
    pub fn mark_truncation_sig_new(&mut self, conv_id: &str, sig: &str) -> bool {
        let Some(entry) = self.by_conv.get_mut(conv_id) else {
            return true;
        };
        entry.seen_truncation_sigs.insert(sig.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_key(checkpoint_id: Option<&str>) -> PrefixEpochKey {
        PrefixEpochKey {
            conversation_id: "conv-1".into(),
            checkpoint_id: checkpoint_id.map(str::to_string),
            model_id: "anthropic/claude-sonnet-4".into(),
            permission_mode: PermissionMode::Secure,
            session_mode: SessionMode::Normal,
            plan_locked: false,
            core_files_fingerprint: "fp-1".into(),
        }
    }

    fn sample_snap(story: &str) -> FrozenPrefixSnapshot {
        FrozenPrefixSnapshot {
            promoted_txt: "Be concise".into(),
            story_txt: story.into(),
            memory_index: "## Indexed Memory\n- `m1` [pattern] Portal".into(),
            recent_sessions: vec![],
            recent_workspace_artifacts: vec![],
        }
    }

    #[test]
    fn epoch_freezes_prefix_and_dedups_unchanged_tail_until_compaction() {
        let mut cache = ConversationContextCache::default();
        let k1 = sample_key(None);
        cache.store_epoch(k1.clone(), sample_snap("story-v1"));

        assert_eq!(cache.get_if_matching(&k1).unwrap().story_txt, "story-v1");
        assert!(cache.check_and_mark_orbit("conv-1", "Goal: ship"));
        assert!(!cache.check_and_mark_orbit("conv-1", "Goal: ship"));
        assert!(cache.check_and_mark_orbit("conv-1", "Goal: ship\n- beat 2"));

        assert!(cache.check_and_mark_artifacts("conv-1", "plan.md:t1"));
        assert!(!cache.check_and_mark_artifacts("conv-1", "plan.md:t1"));
        assert!(cache.check_and_mark_artifacts("conv-1", "plan.md:t2"));

        // Compaction changes checkpoint_id -> misses old epoch and resets delta hashes.
        let k2 = sample_key(Some("cp-2"));
        assert!(cache.get_if_matching(&k2).is_none());
        cache.store_epoch(k2.clone(), sample_snap("story-v2"));
        assert!(cache.check_and_mark_orbit("conv-1", "Goal: ship\n- beat 2"));
    }
}
