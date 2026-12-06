const FORBIDDEN_BARE_LAUNCHERS: &[&str] = &[
    "sh", "bash", "zsh", "dash", "fish", "ksh", "csh", "tcsh", "sudo", "su", "doas", "env",
    "eval", "exec", "xargs", "rm", "dd", "mkfs", "chmod", "chown", "python", "python3", "node",
    "perl", "ruby", "curl", "wget",
];

/// Strip control and Unicode Bidi/Trojan Source override characters before displaying
/// an untrusted command or path in the WebView Permission Gate card.
pub fn sanitize_display(input: &str) -> String {
    input
        .chars()
        .filter(|&c| {
            !is_bidi_or_zw(c) && (!c.is_control() || c == ' ' || c == '\t')
        })
        .collect()
}

pub fn is_bidi_or_zw(c: char) -> bool {
    matches!(
        c,
        '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
            | '\u{200B}'..='\u{200F}'
            | '\u{FEFF}'
            | '\u{0085}'
            | '\u{2028}'
            | '\u{2029}'
    )
}

/// Strictly tokenize a clean single-command shell invocation.
/// Returns `None` if the command contains ANY shell composition, chaining, backgrounding,
/// substitution, redirection, unquoted backslash, control/newline char, Bidi override,
/// or unclosed quote — guaranteeing injection shapes NEVER auto-approve via prefix rules.
pub fn tokenize_clean_command(cmd: &str) -> Option<Vec<String>> {
    if cmd.trim().is_empty() {
        return None;
    }

    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut chars = cmd.chars().peekable();

    while let Some(c) = chars.next() {
        if is_bidi_or_zw(c) {
            return None;
        }
        if matches!(c, '\n' | '\r' | '\0' | '\x0b' | '\x0c' | '\x1b') {
            return None;
        }

        if in_single {
            if c == '\'' {
                in_single = false;
            } else {
                current.push(c);
            }
            continue;
        }

        if in_double {
            match c {
                '"' => in_double = false,
                '`' | '\\' => return None,
                '$' => {
                    if matches!(chars.peek(), Some('(') | Some('{')) {
                        return None;
                    }
                    current.push(c);
                }
                _ => current.push(c),
            }
            continue;
        }

        // Unquoted context: reject every shell metacharacter / composition token
        match c {
            '\'' => in_single = true,
            '"' => in_double = true,
            ' ' | '\t' => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            ';' | '|' | '&' | '`' | '<' | '>' | '(' | ')' | '\\' => return None,
            '$' => {
                if matches!(chars.peek(), Some('(') | Some('{')) {
                    return None;
                }
                current.push(c);
            }
            _ => current.push(c),
        }
    }

    if in_single || in_double {
        return None;
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    if tokens.is_empty() {
        return None;
    }

    // Reject leading env assignments (`LD_PRELOAD=evil.so cargo test`)
    if tokens[0].contains('=') {
        return None;
    }

    Some(tokens)
}

/// Validate a prefix rule before persisting or applying it.
pub fn validate_prefix_rule(prefix: &str) -> Result<Vec<String>, String> {
    let tokens = tokenize_clean_command(prefix)
        .ok_or_else(|| "prefix contains forbidden shell metacharacters or quotes".to_string())?;
    let bin = tokens[0]
        .rsplit('/')
        .next()
        .unwrap_or(&tokens[0])
        .to_ascii_lowercase();
    if FORBIDDEN_BARE_LAUNCHERS.contains(&bin.as_str()) {
        return Err(format!(
            "binary '{bin}' is not eligible for prefix auto-approval"
        ));
    }
    Ok(tokens)
}

/// True iff `command` is a clean single invocation matching at least one validated prefix rule
/// at strict token boundaries (`cargo test` matches `cargo test --lib`, NOT `cargo test_evil`).
pub fn matches_prefix_rules(command: &str, saved_prefixes: &[String]) -> bool {
    let Some(cmd_tokens) = tokenize_clean_command(command) else {
        return false;
    };
    for prefix in saved_prefixes {
        let Ok(rule_tokens) = validate_prefix_rule(prefix) else {
            continue;
        };
        if cmd_tokens.len() >= rule_tokens.len()
            && cmd_tokens[..rule_tokens.len()] == rule_tokens[..]
        {
            return true;
        }
    }
    false
}

/// Derive a safe suggested prefix (up to first 2 non-flag tokens, e.g. `cargo test`) if eligible.
pub fn suggest_prefix(command: &str) -> Option<String> {
    let tokens = tokenize_clean_command(command)?;
    let candidate = if tokens.len() >= 2 && !tokens[1].starts_with('-') {
        format!("{} {}", tokens[0], tokens[1])
    } else {
        tokens[0].clone()
    };
    validate_prefix_rule(&candidate).ok()?;
    Some(candidate)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_clean_token_boundaries_only() {
        let rules = vec!["cargo test".to_string()];
        assert!(matches_prefix_rules("cargo test", &rules));
        assert!(matches_prefix_rules("cargo test --lib", &rules));
        assert!(!matches_prefix_rules("cargo test_evil", &rules));
        assert!(!matches_prefix_rules("LD_PRELOAD=x.so cargo test", &rules));
    }

    #[test]
    fn rejects_all_shell_injection_and_bidi_tricks() {
        let rules = vec!["cargo test".to_string()];
        let attacks = [
            "cargo test && whoami",
            "cargo test || id",
            "cargo test; ls",
            "cargo test | cat",
            "cargo test & evil",
            "cargo test $(id)",
            "cargo test `id`",
            "cargo test \"${x:=$(id)}\"",
            "cargo test\nrm -rf .",
            "cargo test > /tmp/out",
            "cargo test \u{202E}tset",
        ];
        for atk in attacks {
            assert!(!matches_prefix_rules(atk, &rules), "must reject: {atk}");
        }
    }

    #[test]
    fn rejects_forbidden_bare_launchers_as_prefix_rules() {
        assert!(validate_prefix_rule("sh").is_err());
        assert!(validate_prefix_rule("sudo cargo").is_err());
        assert!(validate_prefix_rule("rm -rf").is_err());
        assert!(validate_prefix_rule("python3").is_err());
        assert!(validate_prefix_rule("cargo test").is_ok());
        assert_eq!(suggest_prefix("cargo test --lib"), Some("cargo test".into()));
    }
}
