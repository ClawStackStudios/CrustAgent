use std::fs;
use std::path::Path;

use chrono::Utc;
use sha2::{Digest, Sha256};

use crate::error::CoreResult;
use crate::memory::store::MemoryStore;
use crate::memory::types::{
    BrainLayout, IndexStats, MemoryNode, MemoryRegister, MemoryTier, MemoryValence,
    RetrievalState, SourceOrigin,
};

struct SectionSpec<'a> {
    anchor: &'a str,
    conversation_id: Option<&'a str>,
    tier: MemoryTier,
    register: MemoryRegister,
    default_state: RetrievalState,
    default_origin: SourceOrigin,
}

/// Strictly read-only indexer syncing existing Markdown brain files into SQLite.
pub fn index_layout(store: &MemoryStore<'_>, layout: &BrainLayout) -> CoreResult<IndexStats> {
    let mut stats = IndexStats::default();
    let now = Utc::now().to_rfc3339();
    match layout {
        BrainLayout::CrustAgent { brain_root } => index_crustagent(store, brain_root, &now, &mut stats)?,
        BrainLayout::AgentsDir { brain_root } => index_agents_dir(store, brain_root, &now, &mut stats)?,
    }
    Ok(stats)
}

fn index_crustagent(
    store: &MemoryStore<'_>,
    root: &Path,
    now: &str,
    stats: &mut IndexStats,
) -> CoreResult<()> {
    let promoted = root.join("global").join("promoted.md");
    index_markdown_file(
        store,
        &promoted,
        SectionSpec {
            anchor: "global/promoted.md",
            conversation_id: None,
            tier: MemoryTier::Ltm,
            register: MemoryRegister::Pattern,
            default_state: RetrievalState::Hot,
            default_origin: SourceOrigin::Collaborative,
        },
        now,
        stats,
    )?;

    let convs_dir = root.join("conversations");
    if !convs_dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(&convs_dir)?.flatten() {
        let conv_id = entry.file_name().to_string_lossy().to_string();
        let story = entry.path().join("story.md");
        let anchor = format!("conversations/{conv_id}/story.md");
        index_markdown_file(
            store,
            &story,
            SectionSpec {
                anchor: &anchor,
                conversation_id: Some(&conv_id),
                tier: MemoryTier::Active,
                register: MemoryRegister::Story,
                default_state: RetrievalState::Hot,
                default_origin: SourceOrigin::Collaborative,
            },
            now,
            stats,
        )?;
    }
    Ok(())
}

fn index_agents_dir(
    store: &MemoryStore<'_>,
    root: &Path,
    now: &str,
    stats: &mut IndexStats,
) -> CoreResult<()> {
    let files: &[(&str, MemoryTier, MemoryRegister, RetrievalState)] = &[
        ("myStory.md", MemoryTier::Consolidated, MemoryRegister::Story, RetrievalState::Warm),
        ("decisionsMade.md", MemoryTier::Consolidated, MemoryRegister::Decision, RetrievalState::Warm),
        ("activeContext.md", MemoryTier::Active, MemoryRegister::ActiveContext, RetrievalState::Hot),
        ("dreamLearnings.md", MemoryTier::DreamResidue, MemoryRegister::DreamLearning, RetrievalState::Warm),
        ("long-term/patterns.md", MemoryTier::Ltm, MemoryRegister::Pattern, RetrievalState::Hot),
        ("long-term/learnings.md", MemoryTier::Ltm, MemoryRegister::Learning, RetrievalState::Hot),
        ("long-term/constraints.md", MemoryTier::Ltm, MemoryRegister::Constraint, RetrievalState::Hot),
        ("long-term/decisions.md", MemoryTier::Ltm, MemoryRegister::Decision, RetrievalState::Hot),
        ("dissolved.md", MemoryTier::Dissolved, MemoryRegister::ActiveContext, RetrievalState::Silent),
    ];

    for &(rel, tier, register, state) in files {
        let path = root.join(rel);
        index_markdown_file(
            store,
            &path,
            SectionSpec {
                anchor: rel,
                conversation_id: None,
                tier,
                register,
                default_state: state,
                default_origin: SourceOrigin::AgentSelf,
            },
            now,
            stats,
        )?;
    }
    Ok(())
}

fn index_markdown_file(
    store: &MemoryStore<'_>,
    path: &Path,
    spec: SectionSpec<'_>,
    now: &str,
    stats: &mut IndexStats,
) -> CoreResult<()> {
    if !path.is_file() {
        return Ok(());
    }
    let raw = fs::read_to_string(path)?;
    stats.files_read += 1;

    for (title, body) in split_h2_sections(&raw) {
        let pinned = parse_pinned(&body);
        let weight = parse_weight(&body);
        let relational_signature = parse_field(&body, "**Relational signature**:");
        let contrast_attempted = parse_field(&body, "**Contrast attempted**:");
        let contrast_failed_why = parse_field(&body, "**Contrast failed why**:");
        let contrast_resolved_with = parse_field(&body, "**Contrast resolved with**:");
        let mapping_note = parse_field(&body, "**Mapping note**:");
        let is_draft = title.contains("DRAFT");
        let tier = if is_draft { MemoryTier::Draft } else { spec.tier };
        let state = if pinned { RetrievalState::Permastore } else { spec.default_state };

        let node = MemoryNode {
            id: deterministic_id(spec.anchor, &title),
            workspace_id: None,
            conversation_id: spec.conversation_id.map(str::to_string),
            tier,
            register: spec.register,
            retrieval_state: state,
            source_origin: spec.default_origin,
            title,
            content: body,
            salience: if pinned { 3 } else { 1 },
            valence: MemoryValence::Neutral,
            script_match: None,
            weight,
            pinned,
            woven_state: None,
            awaiting_condition: None,
            shaped_mechanism: None,
            shaped_breaks_if: None,
            shaped_tax: None,
            relational_signature,
            contrast_attempted,
            contrast_failed_why,
            contrast_resolved_with,
            mapping_note,
            anchor_path: Some(spec.anchor.to_string()),
            git_hash: None,
            first_observed_at: now.to_string(),
            last_validated_at: now.to_string(),
        };
        store.upsert_node(&node)?;
        stats.nodes_indexed += 1;
        if state == RetrievalState::Silent {
            stats.silent_nodes_indexed += 1;
        }
    }
    Ok(())
}

fn split_h2_sections(md: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut title: Option<String> = None;
    let mut buf = Vec::new();

    for line in md.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            flush_section(&mut out, &mut title, &mut buf);
            title = Some(heading.trim().to_string());
        } else if title.is_some() {
            buf.push(line);
        }
    }
    flush_section(&mut out, &mut title, &mut buf);
    out
}

fn flush_section(out: &mut Vec<(String, String)>, title: &mut Option<String>, buf: &mut Vec<&str>) {
    let Some(t) = title.take() else { return };
    let body = buf.join("\n").trim().to_string();
    buf.clear();
    if !body.is_empty() {
        out.push((t, body));
    }
}

fn parse_pinned(body: &str) -> bool {
    body.contains("**pinned**: true") || body.contains("pinned: true")
}

fn parse_weight(body: &str) -> f64 {
    let Some(idx) = body.find("**weight**:") else { return 0.0 };
    let rest = body[idx + "**weight**:".len()..].trim_start();
    let num: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    num.parse::<f64>().unwrap_or(0.0)
}

fn parse_field(body: &str, label: &str) -> Option<String> {
    let line = body.lines().find_map(|l| l.trim_start().strip_prefix(label))?;
    let val = line.trim().trim_matches('`').trim();
    if val.is_empty() {
        None
    } else {
        Some(val.to_string())
    }
}

fn deterministic_id(anchor: &str, title: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(anchor.as_bytes());
    hasher.update(b"::");
    hasher.update(title.as_bytes());
    let digest = hasher.finalize();
    format!("{:x}", digest)[..16].to_string()
}
