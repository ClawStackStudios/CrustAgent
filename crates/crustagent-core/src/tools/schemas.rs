use serde_json::{json, Value};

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

/// Deterministic ordered JSON tool schemas (KV-cache friendly).
/// When `brain_only` is true (Pre-Compaction Story Flush), only Brain tools are exposed.
pub fn tool_schemas(brain_only: bool) -> Vec<Value> {
    let mut schemas = Vec::new();

    if !brain_only {
        schemas.push(fn_schema(
            "view_file",
            "Read a UTF-8 file with 1-indexed line numbers (capped at 500 lines / 40 KiB).",
            serde_json::from_value(json!({
                "path": { "type": "string", "description": "Path relative to workspace root or absolute path." },
                "start_line": { "type": "integer", "description": "1-indexed inclusive start line (default 1)." },
                "end_line": { "type": "integer", "description": "1-indexed inclusive end line." }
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
                "limit": { "type": "integer", "description": "Max matches (default 100, max 300)." }
            })).unwrap(),
            vec!["query"],
        ));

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
            "run_command",
            "Execute a shell command inside the workspace (subject to Secure/Turbo Permission Gate and Hard Safety Floor).",
            serde_json::from_value(json!({
                "command": { "type": "string", "description": "Shell command to execute." },
                "cwd": { "type": "string", "description": "Optional working directory (defaults to workspace root)." },
                "timeout_secs": { "type": "integer", "description": "Timeout in seconds (default 120, max 600)." }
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
            "write_artifact",
            "Create or update a Markdown artifact rendered live in the right-side panel.",
            serde_json::from_value(json!({
                "filename": { "type": "string", "description": "Simple .md filename without directories (e.g. 'PLAN.md')." },
                "title": { "type": "string", "description": "Human-readable artifact title." },
                "content": { "type": "string", "description": "Markdown content (GFM, code blocks, Mermaid diagrams)." }
            })).unwrap(),
            vec!["filename", "title", "content"],
        ));

        schemas.push(fn_schema(
            "web_fetch",
            "Fetch a public HTTPS webpage, doc page, JSON, or text document and return clean Markdown/text. Subject to the URL Allow/Deny permission gate (unlisted sites prompt by default; blacklisted sites and private/local networks are hard-denied).",
            serde_json::from_value(json!({
                "url": { "type": "string", "description": "Public https:// URL to fetch." },
                "max_chars": { "type": "integer", "description": "Max returned characters (default 24000, range 1000-24000)." }
            })).unwrap(),
            vec!["url"],
        ));

        schemas.push(fn_schema(
            "web_search",
            "Search the web online using a zero-key HTTPS search provider (DuckDuckGo HTML) and return titles, URLs, and snippets. Routed through the same URL Allow/Deny permission gate.",
            serde_json::from_value(json!({
                "query": { "type": "string", "description": "Search query string." },
                "max_results": { "type": "integer", "description": "Max results to return (default 8, max 15)." }
            })).unwrap(),
            vec!["query"],
        ));
    }

    schemas.push(fn_schema(
        "story_append",
        "Append a present-tense working trail entry to this project's living myStory.md.",
        serde_json::from_value(json!({
            "summary": { "type": "string", "description": "Concise entry headline." },
            "content": { "type": "string", "description": "Honest present-tense trail: what was traced, verified, corrected, or left uncertain." },
            "status": { "type": "string", "enum": ["open", "verified"] }
        })).unwrap(),
        vec!["summary", "content"],
    ));

    schemas.push(fn_schema(
        "story_reflect",
        "Inspect all active project myStory.md entries and optionally reconcile/verify specific entries by ID.",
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

    schemas
}
