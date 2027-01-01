use serde_json::{json, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaMode {
    Normal,
    BrainOnly,
    ReconstructionLocked,
    PlanLocked,
    GlobalMeta,
}

fn fn_schema(name: &str, description: &str, mut props: serde_json::Map<String, Value>, mut required: Vec<&str>) -> Value {
    props.insert(
        "toolSummary".into(),
        json!({ "type": "string", "description": "Short 2-5 word noun summary for activity pill (e.g. 'Read Cargo.toml')" }),
    );
    props.insert(
        "toolAction".into(),
        json!({ "type": "string", "description": "Short 2-5 word -ing progress label (e.g. 'Reading Cargo.toml')" }),
    );
    required.push("toolSummary");
    required.push("toolAction");

    json!({
        "type": "function",
        "function": {
            "name": name,
            "description": description,
            "parameters": {
                "type": "object",
                "properties": Value::Object(props),
                "required": required
            }
        }
    })
}

/// Backward-compatible wrapper.
pub fn tool_schemas(brain_only: bool) -> Vec<Value> {
    tool_schemas_for_mode(if brain_only {
        SchemaMode::BrainOnly
    } else {
        SchemaMode::Normal
    })
}

/// Deterministic ordered JSON tool schemas (KV-cache friendly).
pub fn tool_schemas_for_mode(mode: SchemaMode) -> Vec<Value> {
    let mut schemas = Vec::new();

    if matches!(
        mode,
        SchemaMode::Normal | SchemaMode::PlanLocked | SchemaMode::ReconstructionLocked
    ) {
        schemas.push(fn_schema(
            "view_file",
            "Read a UTF-8 file with 1-indexed line numbers (capped at 800 lines / 46 KiB) or paginate by byte_offset.",
            serde_json::from_value(json!({
                "path": { "type": "string", "description": "Path relative to workspace root or absolute path." },
                "start_line": { "type": "integer", "description": "1-indexed inclusive start line (default 1)." },
                "end_line": { "type": "integer", "description": "1-indexed inclusive end line." },
                "byte_offset": { "type": "integer", "description": "Optional raw byte offset for paginating long/minified files." }
            })).unwrap(),
            vec!["path"],
        ));

        schemas.push(fn_schema(
            "list_dir",
            "List immediate entries in a directory (dirs first, non-recursive).",
            serde_json::from_value(json!({
                "path": { "type": "string", "description": "Directory path (default '.')." },
                "limit": { "type": "integer", "description": "Max entries (default 200, max 500)." }
            })).unwrap(),
            vec![],
        ));

        schemas.push(fn_schema(
            "find_files",
            "Find files by substring or '*' glob respecting .gitignore (skips .git).",
            serde_json::from_value(json!({
                "path": { "type": "string", "description": "Root directory (default '.')." },
                "pattern": { "type": "string", "description": "Filename substring or glob pattern (e.g. '*.rs')." },
                "limit": { "type": "integer", "description": "Max results (default 100, max 500)." }
            })).unwrap(),
            vec!["pattern"],
        ));

        schemas.push(fn_schema(
            "grep_search",
            "Search text or regex across workspace files respecting .gitignore.",
            serde_json::from_value(json!({
                "path": { "type": "string", "description": "Root directory (default '.')." },
                "query": { "type": "string", "description": "Literal text or regex pattern." },
                "is_regex": { "type": "boolean", "description": "Treat query as regex (default false)." },
                "include_glob": { "type": "string", "description": "Optional filename or relative path glob filter (e.g. '*.rs', 'src/*')." },
                "context_lines": { "type": "integer", "description": "Optional surrounding lines before/after each match (0-5, default 0)." },
                "limit": { "type": "integer", "description": "Max matches (default 100, max 300)." }
            })).unwrap(),
            vec!["query"],
        ));

    }

    if mode == SchemaMode::Normal {
        schemas.push(fn_schema(
            "write_to_file",
            "Create or atomically overwrite a file (auto-creates parent directories).",
            serde_json::from_value(json!({
                "path": { "type": "string", "description": "Target file path." },
                "content": { "type": "string", "description": "Complete file contents." },
                "overwrite": { "type": "boolean", "description": "Allow overwriting an existing file (default false)." }
            })).unwrap(),
            vec!["path", "content"],
        ));

        schemas.push(fn_schema(
            "replace_file_content",
            "Replace an exact target substring within a 1-indexed inclusive line range (preserves CRLF/LF).",
            serde_json::from_value(json!({
                "path": { "type": "string" },
                "start_line": { "type": "integer" },
                "end_line": { "type": "integer" },
                "target_content": { "type": "string" },
                "replacement_content": { "type": "string" },
                "allow_multiple": { "type": "boolean" }
            })).unwrap(),
            vec!["path", "start_line", "end_line", "target_content", "replacement_content"],
        ));

        schemas.push(fn_schema(
            "multi_replace_file_content",
            "Atomically apply multiple non-overlapping 1-indexed line-range replacements to a single file (all-or-nothing, preserves CRLF/LF).",
            serde_json::from_value(json!({
                "path": { "type": "string" },
                "chunks": {
                    "type": "array",
                    "description": "Up to 50 non-overlapping replacement chunks.",
                    "items": {
                        "type": "object",
                        "properties": {
                            "start_line": { "type": "integer" },
                            "end_line": { "type": "integer" },
                            "target_content": { "type": "string" },
                            "replacement_content": { "type": "string" },
                            "allow_multiple": { "type": "boolean" }
                        },
                        "required": ["start_line", "end_line", "target_content", "replacement_content"]
                    }
                }
            })).unwrap(),
            vec!["path", "chunks"],
        ));

        schemas.push(fn_schema(
            "run_command",
            "Execute a shell command inside the workspace (subject to Secure/Turbo Permission Gate and Hard Safety Floor). Pass wait_ms (0-10000) to detach long-running commands/daemons into background.",
            serde_json::from_value(json!({
                "command": { "type": "string", "description": "Shell command to execute." },
                "cwd": { "type": "string", "description": "Optional working directory (defaults to workspace root)." },
                "timeout_secs": { "type": "integer", "description": "Timeout in seconds (default 120, max 600)." },
                "wait_ms": { "type": "integer", "description": "Optional ms (0-10000) to wait synchronously before returning task_id while command continues running in background." },
                "is_daemon": { "type": "boolean", "description": "Mark as a long-running daemon/dev server (no default exit expected)." },
                "run_persistent": { "type": "boolean", "description": "Run inside a persistent shell session that preserves cwd and exported env vars across calls." },
                "terminal_id": { "type": "string", "description": "Reuse an existing persistent shell session returned by a prior run_persistent call." }
            })).unwrap(),
            vec!["command"],
        ));

        schemas.push(fn_schema(
            "kill_command",
            "Terminate a running command owned by this session using its command_id.",
            serde_json::from_value(json!({
                "command_id": { "type": "string" }
            })).unwrap(),
            vec!["command_id"],
        ));

        schemas.push(fn_schema(
            "manage_task",
            "List, inspect status/output, or kill background agent tasks owned by this conversation.",
            serde_json::from_value(json!({
                "action": { "type": "string", "enum": ["list", "status", "kill"] },
                "task_id": { "type": "string", "description": "Required for 'status' and 'kill'." }
            })).unwrap(),
            vec!["action"],
        ));

        schemas.push(fn_schema(
            "schedule",
            "List, create, pause, resume, or delete persistent recurring automations for this workspace.",
            serde_json::from_value(json!({
                "action": { "type": "string", "enum": ["list", "create", "pause", "resume", "delete"] },
                "automation_id": { "type": "string", "description": "Required for pause, resume, delete." },
                "name": { "type": "string", "description": "Short automation title (required for create)." },
                "prompt": { "type": "string", "description": "Instructions to execute on each run (required for create)." },
                "cadence": { "type": "string", "enum": ["hourly", "daily", "weekday", "weekly", "custom"] },
                "time_hhmm": { "type": "string", "description": "24-hour local time HH:MM (default 09:00)." },
                "cron_expr": { "type": "string", "description": "5-field cron expression when cadence='custom'." },
                "conversation_mode": { "type": "string", "enum": ["same", "new"] },
                "model_id": { "type": "string" },
                "enabled": { "type": "boolean" }
            })).unwrap(),
            vec!["action"],
        ));

    }

    if matches!(mode, SchemaMode::Normal | SchemaMode::PlanLocked | SchemaMode::GlobalMeta) {
        schemas.push(fn_schema(
            "write_artifact",
            "Create or update a Markdown artifact + .metadata.json sidecar in this conversation's brain directory.",
            serde_json::from_value(json!({
                "filename": { "type": "string", "description": "Simple .md filename without directories (e.g. 'task_list.md', 'walkthrough.md', 'PLAN.md')." },
                "title": { "type": "string", "description": "Human-readable artifact title." },
                "summary": { "type": "string", "description": "Optional 1-2 sentence summary stored in .metadata.json and index." },
                "content": { "type": "string", "description": "Markdown content (GFM, code blocks, Mermaid diagrams)." },
                "artifact_kind": { "type": "string", "enum": ["general", "task_list", "walkthrough", "plan"], "description": "Semantic artifact kind ('task_list' for live checklists, 'walkthrough' for completion summaries, 'plan' for implementation plans)." },
                "push_to_user": { "type": "boolean", "description": "Surface an inline push card in chat and open/update in the right panel (set true for task_list.md, walkthrough.md, and plans)." },
                "request_feedback": { "type": "boolean", "description": "Mark artifact as requesting user review with a Proceed action in the inline push card." }
            })).unwrap(),
            vec!["filename", "title", "content"],
        ));

        if matches!(mode, SchemaMode::Normal | SchemaMode::PlanLocked) {
            schemas.push(fn_schema(
                "web_fetch",
                "Fetch a public HTTPS webpage, doc page, JSON, or text document and return clean Markdown/text. Subject to the URL Allow/Deny permission gate.",
                serde_json::from_value(json!({
                    "url": { "type": "string", "description": "Public https:// URL to fetch." },
                    "max_chars": { "type": "integer", "description": "Max returned characters (default 24000, range 1000-24000)." }
                })).unwrap(),
                vec!["url"],
            ));

            schemas.push(fn_schema(
                "web_search",
                "Search the web online using a zero-key HTTPS search provider (DuckDuckGo HTML) and return titles, URLs, and snippets. Routed through the URL Allow/Deny permission gate.",
                serde_json::from_value(json!({
                    "query": { "type": "string", "description": "Search query string." },
                    "max_results": { "type": "integer", "description": "Max results to return (default 8, max 15)." }
                })).unwrap(),
                vec!["query"],
            ));
        }

        schemas.push(fn_schema(
            "ask_question",
            "Ask the user 1-5 structured multiple-choice clarification questions (with optional multi-select and free-text write-in). Pauses cleanly until answered or skipped.",
            serde_json::from_value(json!({
                "questions": {
                    "type": "array",
                    "description": "1-5 questions to ask the user.",
                    "items": {
                        "type": "object",
                        "properties": {
                            "question": { "type": "string" },
                            "options": { "type": "array", "items": { "type": "string" }, "description": "2-10 selectable options (prefix recommended choice with '(Recommended)')." },
                            "is_multi_select": { "type": "boolean" }
                        },
                        "required": ["question", "options"]
                    }
                }
            })).unwrap(),
            vec!["questions"],
        ));

        schemas.push(fn_schema(
            "update_steps",
            "Show the user a live checklist of 1-12 ordered steps you are executing (send the full list each call; mark finished steps 'done' and active ones 'in_progress').",
            serde_json::from_value(json!({
                "steps": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "title": { "type": "string", "description": "Short imperative step label (2-6 words)." },
                            "status": { "type": "string", "enum": ["pending", "in_progress", "done", "skipped", "failed"] }
                        },
                        "required": ["title", "status"]
                    }
                }
            })).unwrap(),
            vec!["steps"],
        ));

        if mode == SchemaMode::Normal {
            schemas.push(fn_schema(
                "brain_enter_reconstruction",
                "Enter /session-open reconstruction_locked mode when the user opens a new session with a returning greeting (e.g. 'Hello CrustAgent, my name is ...').",
                serde_json::from_value(json!({
                    "intent": { "type": "string", "description": "Session intent extracted from the user's opening greeting." }
                })).unwrap(),
                vec![],
            ));
        }
    }

    if matches!(
        mode,
        SchemaMode::Normal | SchemaMode::ReconstructionLocked | SchemaMode::PlanLocked | SchemaMode::GlobalMeta
    ) {
        schemas.push(fn_schema(
            "brain_read_history",
            "Read ~/.crustagent/history.jsonl reverse-chronologically (newest sessions first).",
            serde_json::from_value(json!({
                "workspace_only": { "type": "boolean", "description": "Filter to active workspace only (default true)." },
                "user_name": { "type": "string", "description": "Optional user_name filter." },
                "limit": { "type": "integer", "description": "Max sessions (default 20, max 50)." }
            })).unwrap(),
            vec![],
        ));

        schemas.push(fn_schema(
            "brain_user_profile",
            "Get or set the user's name and preferred address in user_profile.json.",
            serde_json::from_value(json!({
                "action": { "type": "string", "enum": ["get", "set"] },
                "user_name": { "type": "string", "description": "Required when action='set'." },
                "preferred_address": { "type": "string", "description": "Optional preferred form of address." }
            })).unwrap(),
            vec!["action"],
        ));

        schemas.push(fn_schema(
            "brain_core_file",
            "Read or write one of the 4 optional global identity files in ~/.crustagent/ (IDENTITY.md <=1000, SOUL.md <=2000, USER.md <=4000, TOOLS.md <=2000 chars). Global-only, sibling to CRUSTAGENT.md.",
            serde_json::from_value(json!({
                "action": { "type": "string", "enum": ["read", "write"] },
                "file": { "type": "string", "enum": ["IDENTITY.md", "SOUL.md", "USER.md", "TOOLS.md"] },
                "content": { "type": "string", "description": "Markdown body required when action='write'." }
            })).unwrap(),
            vec!["action", "file"],
        ));

        schemas.push(fn_schema(
            "memory_search",
            "Search indexed long-term and episodic memory nodes by keyword (SQLite FTS5 BM25; excludes silent/dissolved entries).",
            serde_json::from_value(json!({
                "query": { "type": "string", "description": "Keywords or phrase to search." },
                "limit": { "type": "integer", "description": "Max hits (default 10, max 30)." }
            })).unwrap(),
            vec!["query"],
        ));

        schemas.push(fn_schema(
            "memory_get",
            "Fetch a single indexed memory node by node_id, including provenance, shaped mechanism, and contrast fields.",
            serde_json::from_value(json!({
                "node_id": { "type": "string", "description": "Exact node ID returned by memory_search." }
            })).unwrap(),
            vec!["node_id"],
        ));

        schemas.push(fn_schema(
            "brain_read_story",
            "Read brain/<conversation-id>/story.md verbatim (current or prior same-workspace session).",
            serde_json::from_value(json!({
                "conversation_id": { "type": "string", "description": "Optional conversation ID (defaults to active session)." }
            })).unwrap(),
            vec![],
        ));

        schemas.push(fn_schema(
            "list_artifacts",
            "List Markdown artifacts + summaries + UTC timestamps for the current session or across the active workspace.",
            serde_json::from_value(json!({
                "scope": { "type": "string", "enum": ["current_session", "workspace"], "description": "Default 'current_session'." },
                "conversation_id": { "type": "string", "description": "Optional specific same-workspace conversation ID." },
                "limit": { "type": "integer", "description": "Max workspace artifacts (default 30)." }
            })).unwrap(),
            vec![],
        ));

        schemas.push(fn_schema(
            "read_artifact",
            "Read a Markdown artifact from the current session or a prior same-workspace session.",
            serde_json::from_value(json!({
                "filename": { "type": "string", "description": "Artifact filename (e.g. 'PLAN.md')." },
                "conversation_id": { "type": "string", "description": "Optional same-workspace conversation ID (defaults to active session)." },
                "start_line": { "type": "integer" },
                "end_line": { "type": "integer" }
            })).unwrap(),
            vec!["filename"],
        ));

        schemas.push(fn_schema(
            "brain_read_transcript",
            "Walk a same-workspace session's transcript backwards (newest step_index first) or read a specific step_index.",
            serde_json::from_value(json!({
                "conversation_id": { "type": "string", "description": "Optional same-workspace conversation ID (defaults to active session)." },
                "tail": { "type": "integer", "description": "Number of recent steps to walk backwards (default 20, max 50)." },
                "step_index": { "type": "integer", "description": "Optional exact step_index to read from transcript_full.jsonl." },
                "full": { "type": "boolean", "description": "Read full untruncated entries (default false -> uses transcript_compact.jsonl)." }
            })).unwrap(),
            vec![],
        ));

        schemas.push(fn_schema(
            "read_skill",
            "Load the full SKILL.md instructions for an installed global or workspace skill by name.",
            serde_json::from_value(json!({
                "name": { "type": "string", "description": "Skill name (e.g. 'session-open', 'session-close')." }
            })).unwrap(),
            vec!["name"],
        ));
    }

    if mode != SchemaMode::ReconstructionLocked {
        schemas.push(fn_schema(
            "story_append",
            "Append a timestamped working trail entry to this session's story.md and project brain.",
            serde_json::from_value(json!({
                "summary": { "type": "string", "description": "Concise entry headline." },
                "content": { "type": "string", "description": "Honest present-tense trail: what was traced, verified, corrected, or left uncertain." },
                "status": { "type": "string", "enum": ["open", "verified"] },
                "artifact_refs": { "type": "array", "items": { "type": "string" }, "description": "Optional artifact filenames linked to this entry." }
            })).unwrap(),
            vec!["summary", "content"],
        ));

        schemas.push(fn_schema(
            "story_reflect",
            "Inspect all active project story entries with timestamps and optionally reconcile/verify specific entries by ID.",
            serde_json::from_value(json!({
                "updates": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "id": { "type": "string" },
                            "summary": { "type": "string" },
                            "content": { "type": "string" },
                            "status": { "type": "string", "enum": ["open", "verified"] }
                        },
                        "required": ["id"]
                    }
                }
            })).unwrap(),
            vec![],
        ));

        schemas.push(fn_schema(
            "story_update_sections",
            "Update the active session story.md sections (User, Goal, Trajectory, Open Threads) for clean backward walks and /session-close.",
            serde_json::from_value(json!({
                "user": { "type": "string" },
                "goal": { "type": "string" },
                "trajectory": { "type": "string" },
                "open_threads": { "type": "string" }
            })).unwrap(),
            vec![],
        ));

        schemas.push(fn_schema(
            "brain_promote",
            "Promote a verified, durable cross-project habit or preference into global/promoted.md.",
            serde_json::from_value(json!({
                "summary": { "type": "string" },
                "content": { "type": "string" },
                "existing_promoted_id": { "type": "string", "description": "Optional pr_... ID to refine in place." },
                "source_story_id": { "type": "string", "description": "Optional st_... ID this came from." }
            })).unwrap(),
            vec!["summary", "content"],
        ));

        schemas.push(fn_schema(
            "brain_forget",
            "Permanently hard-delete a stale or superseded entry from myStory.md or global/promoted.md.",
            serde_json::from_value(json!({
                "entry_id": { "type": "string", "description": "Short entry ID (st_... or pr_...)." },
                "tier": { "type": "string", "enum": ["story", "promoted"] }
            })).unwrap(),
            vec!["entry_id", "tier"],
        ));
    }

    schemas
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn global_meta_allows_identity_story_artifacts_and_blocks_code_and_shell() {
        let names: Vec<String> = tool_schemas_for_mode(SchemaMode::GlobalMeta)
            .into_iter()
            .filter_map(|v| v["function"]["name"].as_str().map(str::to_string))
            .collect();
        for allowed in [
            "brain_core_file",
            "write_artifact",
            "read_artifact",
            "list_artifacts",
            "brain_read_history",
            "brain_read_story",
            "brain_read_transcript",
            "memory_search",
            "memory_get",
            "story_append",
            "brain_promote",
            "ask_question",
            "update_steps",
        ] {
            assert!(names.iter().any(|n| n == allowed), "missing {allowed}");
        }
        for blocked in [
            "run_command",
            "write_to_file",
            "replace_file_content",
            "multi_replace_file_content",
            "view_file",
            "web_fetch",
            "web_search",
        ] {
            assert!(!names.iter().any(|n| n == blocked), "unexpectedly allowed {blocked}");
        }
    }

    #[test]
    fn plan_locked_allows_read_only_and_write_artifact_but_blocks_mutations() {
        let names: Vec<String> = tool_schemas_for_mode(SchemaMode::PlanLocked)
            .into_iter()
            .filter_map(|v| v["function"]["name"].as_str().map(str::to_string))
            .collect();
        assert!(names.contains(&"view_file".to_string()));
        assert!(names.contains(&"write_artifact".to_string()));
        assert!(!names.contains(&"write_to_file".to_string()));
        assert!(!names.contains(&"replace_file_content".to_string()));
        assert!(!names.contains(&"multi_replace_file_content".to_string()));
        assert!(!names.contains(&"run_command".to_string()));
    }

    #[test]
    fn reconstruction_locked_allows_read_only_fs_and_blocks_mutations() {
        let names: Vec<String> = tool_schemas_for_mode(SchemaMode::ReconstructionLocked)
            .into_iter()
            .filter_map(|v| v["function"]["name"].as_str().map(str::to_string))
            .collect();
        assert!(names.contains(&"view_file".to_string()));
        assert!(names.contains(&"list_dir".to_string()));
        assert!(names.contains(&"find_files".to_string()));
        assert!(names.contains(&"grep_search".to_string()));
        assert!(names.contains(&"brain_read_story".to_string()));
        assert!(!names.contains(&"write_to_file".to_string()));
        assert!(!names.contains(&"multi_replace_file_content".to_string()));
        assert!(!names.contains(&"run_command".to_string()));
    }
}
