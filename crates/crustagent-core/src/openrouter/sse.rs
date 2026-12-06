use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::CoreError;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct TokenUsage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub total_tokens: u64,
    pub reasoning_tokens: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CompletedToolCall {
    pub index: usize,
    pub id: String,
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, Clone)]
pub enum StreamEvent {
    Keepalive,
    ReasoningDelta(String),
    TextDelta(String),
    ToolCallProgress {
        index: usize,
        id: Option<String>,
        name: Option<String>,
    },
    Usage(TokenUsage),
    StreamEnd {
        finish_reason: Option<String>,
        tool_calls: Vec<CompletedToolCall>,
        reasoning_details: Vec<Value>,
        usage: Option<TokenUsage>,
    },
}

#[derive(Default)]
struct PartialToolCall {
    id: String,
    name: String,
    arguments: String,
}

/// Sans-I/O byte-chunk SSE parser handling arbitrary chunk boundaries, multi-byte UTF-8 splits,
/// `: OPENROUTER PROCESSING` keepalives, HTTP 200 mid-stream errors, two-track reasoning extraction
/// (no duplication between `reasoning` and `reasoning_details`), and fragmented multi-index tool calls.
#[derive(Default)]
pub struct SseParser {
    line_buf: Vec<u8>,
    pending_tools: BTreeMap<usize, PartialToolCall>,
    reasoning_details: Vec<Value>,
    last_usage: Option<TokenUsage>,
    finish_reason: Option<String>,
    finished: bool,
}

impl SseParser {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push_bytes(&mut self, bytes: &[u8]) -> Result<Vec<StreamEvent>, CoreError> {
        let mut events = Vec::new();
        for &b in bytes {
            if b == b'\n' {
                if self.line_buf.last() == Some(&b'\r') {
                    self.line_buf.pop();
                }
                let line = String::from_utf8_lossy(&self.line_buf).into_owned();
                self.line_buf.clear();
                self.handle_line(&line, &mut events)?;
            } else {
                self.line_buf.push(b);
            }
        }
        Ok(events)
    }

    /// Flush remaining buffered state on clean EOF if `[DONE]` was omitted by a provider.
    pub fn finish(&mut self) -> Result<Vec<StreamEvent>, CoreError> {
        let mut events = Vec::new();
        if !self.line_buf.is_empty() {
            if self.line_buf.last() == Some(&b'\r') {
                self.line_buf.pop();
            }
            let line = String::from_utf8_lossy(&self.line_buf).into_owned();
            self.line_buf.clear();
            self.handle_line(&line, &mut events)?;
        }
        if !self.finished {
            self.finished = true;
            events.push(self.build_stream_end());
        }
        Ok(events)
    }

    fn handle_line(&mut self, line: &str, out: &mut Vec<StreamEvent>) -> Result<(), CoreError> {
        if line.is_empty() {
            return Ok(());
        }
        if line.starts_with(':') {
            out.push(StreamEvent::Keepalive);
            return Ok(());
        }
        let Some(rest) = line.strip_prefix("data:") else {
            return Ok(());
        };
        let payload = rest.strip_prefix(' ').unwrap_or(rest).trim();
        if payload.is_empty() {
            return Ok(());
        }
        if payload == "[DONE]" {
            if !self.finished {
                self.finished = true;
                out.push(self.build_stream_end());
            }
            return Ok(());
        }

        let val: Value = serde_json::from_str(payload).map_err(|e| {
            CoreError::OpenRouterUpstream(format!("malformed SSE JSON frame: {e}"))
        })?;

        // 1. Inspect mid-stream HTTP 200 error BEFORE normal delta extraction
        if let Some(err_obj) = val.get("error") {
            let msg = err_obj
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("upstream mid-stream error");
            return Err(CoreError::OpenRouterUpstream(msg.to_string()));
        }

        // 2. Capture usage whenever non-null
        if let Some(u) = val.get("usage").filter(|v| v.is_object()) {
            let usage = TokenUsage {
                prompt_tokens: u.get("prompt_tokens").and_then(Value::as_u64).unwrap_or(0),
                completion_tokens: u
                    .get("completion_tokens")
                    .and_then(Value::as_u64)
                    .unwrap_or(0),
                total_tokens: u.get("total_tokens").and_then(Value::as_u64).unwrap_or(0),
                reasoning_tokens: u
                    .pointer("/completion_tokens_details/reasoning_tokens")
                    .and_then(Value::as_u64),
            };
            self.last_usage = Some(usage.clone());
            out.push(StreamEvent::Usage(usage));
        }

        let Some(choice) = val
            .get("choices")
            .and_then(Value::as_array)
            .and_then(|arr| arr.first())
        else {
            return Ok(());
        };

        if let Some(fr) = choice.get("finish_reason").and_then(Value::as_str) {
            if fr == "error" {
                return Err(CoreError::OpenRouterUpstream(
                    "upstream provider terminated stream with finish_reason=error".into(),
                ));
            }
            self.finish_reason = Some(fr.to_string());
        }

        let Some(delta) = choice.get("delta").filter(|v| v.is_object()) else {
            return Ok(());
        };

        // 3. Two-track reasoning extraction:
        //    Track A: preserve raw `reasoning_details` for Anthropic/Gemini tool-call round-tripping
        if let Some(details) = delta.get("reasoning_details").and_then(Value::as_array) {
            for item in details {
                self.reasoning_details.push(item.clone());
            }
        }
        //    Track B: exclusive UI display text precedence (avoids double-append)
        if let Some(r) = delta
            .get("reasoning")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            out.push(StreamEvent::ReasoningDelta(r.to_string()));
        } else if let Some(rc) = delta
            .get("reasoning_content")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            out.push(StreamEvent::ReasoningDelta(rc.to_string()));
        } else if let Some(details) = delta.get("reasoning_details").and_then(Value::as_array) {
            for item in details {
                if let Some(text) = item
                    .get("text")
                    .or_else(|| item.get("summary"))
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                {
                    out.push(StreamEvent::ReasoningDelta(text.to_string()));
                }
            }
        }

        // 4. Text content delta
        if let Some(content) = delta
            .get("content")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            out.push(StreamEvent::TextDelta(content.to_string()));
        }

        // 5. Fragmented tool_calls accumulation keyed by `index`
        if let Some(calls) = delta.get("tool_calls").and_then(Value::as_array) {
            for tc in calls {
                let idx = tc.get("index").and_then(Value::as_u64).unwrap_or(0) as usize;
                let entry = self.pending_tools.entry(idx).or_default();
                let mut progress_id = None;
                let mut progress_name = None;

                if let Some(id) = tc.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                    entry.id = id.to_string();
                    progress_id = Some(entry.id.clone());
                }
                if let Some(func) = tc.get("function") {
                    if let Some(name) = func
                        .get("name")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                    {
                        entry.name.push_str(name);
                        progress_name = Some(entry.name.clone());
                    }
                    if let Some(args) = func.get("arguments").and_then(Value::as_str) {
                        entry.arguments.push_str(args);
                    }
                }
                if progress_id.is_some() || progress_name.is_some() {
                    out.push(StreamEvent::ToolCallProgress {
                        index: idx,
                        id: progress_id,
                        name: progress_name,
                    });
                }
            }
        }

        Ok(())
    }

    fn build_stream_end(&mut self) -> StreamEvent {
        let tool_calls = std::mem::take(&mut self.pending_tools)
            .into_iter()
            .filter(|(_, tc)| !tc.name.is_empty())
            .map(|(index, tc)| {
                let id = if tc.id.is_empty() {
                    format!("call_{index}")
                } else {
                    tc.id
                };
                let arguments = if tc.arguments.trim().is_empty() {
                    "{}".to_string()
                } else {
                    tc.arguments
                };
                CompletedToolCall {
                    index,
                    id,
                    name: tc.name,
                    arguments,
                }
            })
            .collect();

        StreamEvent::StreamEnd {
            finish_reason: self.finish_reason.take(),
            tool_calls,
            reasoning_details: std::mem::take(&mut self.reasoning_details),
            usage: self.last_usage.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_keepalive_two_track_reasoning_utf8_split_and_multi_tool_calls() {
        let stream = concat!(
            ": OPENROUTER PROCESSING\r\n\r\n",
            "data: {\"choices\":[{\"delta\":{\"reasoning\":\"Think \",\"reasoning_details\":[{\"type\":\"reasoning.text\",\"text\":\"Think \"}]}}]}\r\n",
            "data: {\"choices\":[{\"delta\":{\"content\":\"Hello 🦀\"}}]}\n",
            "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_a\",\"function\":{\"name\":\"view_file\",\"arguments\":\"{\\\"path\\\":\\\"\"}}]}}]}\n",
            "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":1,\"id\":\"call_b\",\"function\":{\"name\":\"list_dir\",\"arguments\":\"\"}}]}}]}\n",
            "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"README.md\\\"}\"}}]},\"finish_reason\":\"tool_calls\"}]}\n",
            "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":120,\"completion_tokens\":45,\"total_tokens\":165,\"completion_tokens_details\":{\"reasoning_tokens\":12}}}\n",
            "data: [DONE]\n"
        );

        let mut parser = SseParser::new();
        let mut all = Vec::new();
        // Feed 3 bytes at a time to stress-test multi-byte UTF-8 and line boundary splits
        for chunk in stream.as_bytes().chunks(3) {
            all.extend(parser.push_bytes(chunk).unwrap());
        }

        let reasoning: String = all
            .iter()
            .filter_map(|e| match e {
                StreamEvent::ReasoningDelta(s) => Some(s.as_str()),
                _ => None,
            })
            .collect();
        // Must NOT double-append reasoning when both `reasoning` and `reasoning_details` appear
        assert_eq!(reasoning, "Think ");

        let text: String = all
            .iter()
            .filter_map(|e| match e {
                StreamEvent::TextDelta(s) => Some(s.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(text, "Hello 🦀");

        let end = all
            .iter()
            .find_map(|e| match e {
                StreamEvent::StreamEnd {
                    tool_calls,
                    reasoning_details,
                    usage,
                    ..
                } => Some((tool_calls, reasoning_details, usage)),
                _ => None,
            })
            .expect("StreamEnd emitted");
        assert_eq!(end.0.len(), 2);
        assert_eq!(end.0[0].id, "call_a");
        assert_eq!(end.0[0].arguments, "{\"path\":\"README.md\"}");
        assert_eq!(end.0[1].arguments, "{}");
        assert_eq!(end.1.len(), 1);
        assert_eq!(end.2.as_ref().unwrap().total_tokens, 165);
    }

    #[test]
    fn detects_http_200_mid_stream_error() {
        let mut parser = SseParser::new();
        let err = parser.push_bytes(
            b"data: {\"error\":{\"code\":502,\"message\":\"Provider overloaded\"}}\n",
        );
        assert!(err.is_err());
    }
}
