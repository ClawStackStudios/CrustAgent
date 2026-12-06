use std::net::{IpAddr, SocketAddr};

use serde::{Deserialize, Serialize};
use url::{Host, Url};

use crate::error::{CoreError, CoreResult};

const MAX_URL_LEN: usize = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WebRuleAction {
    Allow,
    Deny,
}

impl WebRuleAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Deny => "deny",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "allow" => Some(Self::Allow),
            "deny" => Some(Self::Deny),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebPermissionRuleRecord {
    pub id: String,
    pub workspace_id: Option<String>,
    pub action: WebRuleAction,
    pub pattern: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedWebTarget {
    pub normalized_url: String,
    pub host: String,
    pub port: u16,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebRuleMatch {
    Denied { pattern: String },
    Allowed { pattern: String },
    Unmatched,
}

/// Hard Network Safety Floor: strict `https://` only, no embedded credentials,
/// punycode/lowercase host normalization, and immediate blocking of local/private hostnames and IPs.
pub fn parse_and_validate_https_url(raw: &str) -> CoreResult<ParsedWebTarget> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(CoreError::Validation("URL cannot be empty".into()));
    }
    if trimmed.len() > MAX_URL_LEN {
        return Err(CoreError::Validation(format!(
            "URL exceeds maximum length ({MAX_URL_LEN} bytes)"
        )));
    }
    if trimmed.bytes().any(|b| b < 0x20 || b == 0x7f) {
        return Err(CoreError::Validation(
            "URL contains forbidden control characters".into(),
        ));
    }

    let parsed = Url::parse(trimmed)
        .map_err(|e| CoreError::Validation(format!("Invalid URL '{trimmed}': {e}")))?;

    if parsed.scheme() != "https" {
        return Err(CoreError::BoundaryViolation(format!(
            "Hard Network Safety Floor: only https:// URLs are permitted (got '{}://')",
            parsed.scheme()
        )));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(CoreError::BoundaryViolation(
            "Hard Network Safety Floor: URLs with embedded credentials (user:pass@) are blocked"
                .into(),
        ));
    }

    let host_str = match parsed.host() {
        Some(Host::Domain(d)) => {
            let clean = d.trim_end_matches('.').to_ascii_lowercase();
            if is_blocked_hostname(&clean) {
                return Err(CoreError::BoundaryViolation(format!(
                    "Hard Network Safety Floor: local/internal host '{clean}' is blocked"
                )));
            }
            clean
        }
        Some(Host::Ipv4(ip)) => {
            if is_blocked_ip(IpAddr::V4(ip)) {
                return Err(CoreError::BoundaryViolation(format!(
                    "Hard Network Safety Floor: private/reserved IPv4 '{ip}' is blocked"
                )));
            }
            ip.to_string()
        }
        Some(Host::Ipv6(ip)) => {
            if is_blocked_ip(IpAddr::V6(ip)) {
                return Err(CoreError::BoundaryViolation(format!(
                    "Hard Network Safety Floor: private/reserved IPv6 '{ip}' is blocked"
                )));
            }
            ip.to_string()
        }
        None => return Err(CoreError::Validation("URL is missing a host".into())),
    };

    let port = parsed.port_or_known_default().unwrap_or(443);
    let path = parsed.path().to_string();

    Ok(ParsedWebTarget {
        normalized_url: parsed.as_str().to_string(),
        host: host_str,
        port,
        path,
    })
}

/// Resolve DNS for a validated target and fail closed if ANY returned address is
/// loopback, RFC1918 private, link-local (cloud metadata), CGNAT, ULA, or reserved.
pub async fn resolve_and_verify_public_addrs(
    host: &str,
    port: u16,
) -> CoreResult<Vec<SocketAddr>> {
    if let Ok(ip) = host.parse::<IpAddr>() {
        if is_blocked_ip(ip) {
            return Err(CoreError::BoundaryViolation(format!(
                "Hard Network Safety Floor: private/reserved IP '{ip}' is blocked"
            )));
        }
        return Ok(vec![SocketAddr::new(ip, port)]);
    }

    let addrs: Vec<SocketAddr> = tokio::net::lookup_host((host, port))
        .await
        .map_err(|e| CoreError::Io(format!("DNS resolution failed for '{host}': {e}")))?
        .collect();

    if addrs.is_empty() {
        return Err(CoreError::Io(format!(
            "DNS resolution returned no addresses for '{host}'"
        )));
    }

    for addr in &addrs {
        if is_blocked_ip(addr.ip()) {
            return Err(CoreError::BoundaryViolation(format!(
                "Hard Network Safety Floor: '{host}' resolved to private/reserved IP '{}' (SSRF blocked)",
                addr.ip()
            )));
        }
    }

    Ok(addrs)
}

pub fn is_blocked_hostname(host: &str) -> bool {
    let h = host.trim_end_matches('.').to_ascii_lowercase();
    if h.is_empty()
        || h == "localhost"
        || h.ends_with(".localhost")
        || h.ends_with(".local")
        || h.ends_with(".internal")
        || h.ends_with(".home.arpa")
        || h == "metadata.google.internal"
    {
        return true;
    }
    // Single-label non-IP hostnames (e.g. `redis`, `intranet`, `db`) are local network names
    !h.contains('.')
}

pub fn is_blocked_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, _, _] = v4.octets();
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_documentation()
                || v4.is_unspecified()
                || v4.is_multicast()
                || a == 0 // 0.0.0.0/8 "this network"
                || (a == 100 && (b & 0b1100_0000) == 64) // 100.64.0.0/10 CGNAT
                || (a == 198 && (b == 18 || b == 19)) // 198.18.0.0/15 benchmarking
                || a >= 240 // 240.0.0.0/4 reserved
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_blocked_ip(IpAddr::V4(v4));
            }
            let segs = v6.segments();
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (segs[0] & 0xfe00) == 0xfc00 // fc00::/7 Unique Local (ULA)
                || (segs[0] & 0xffc0) == 0xfe80 // fe80::/10 Link-Local
                || (segs[0] & 0xffc0) == 0xfec0 // fec0::/10 Site-Local (deprecated)
                || (segs[0] == 0x2001 && segs[1] == 0x0db8) // 2001:db8::/32 Documentation
                || (segs[0] == 0x0100 && segs[1] == 0 && segs[2] == 0 && segs[3] == 0) // 100::/64 discard
        }
    }
}

/// Normalize & validate user-supplied web allow/deny patterns into one of three canonical forms:
/// - Exact host: `docs.rs`
/// - Subdomain wildcard: `*.github.com` (requires >= 2 base labels; rejects `*.com`, `*`)
/// - Host + path prefix: `github.com/rust-lang/`
pub fn normalize_web_pattern(raw: &str) -> CoreResult<String> {
    let mut s = raw.trim();
    if s.is_empty() {
        return Err(CoreError::Validation("Site pattern cannot be empty".into()));
    }
    if s.len() > 512 || s.bytes().any(|b| b <= 0x20 || b == 0x7f) {
        return Err(CoreError::Validation(
            "Site pattern contains whitespace, control characters, or exceeds max length".into(),
        ));
    }
    if s.contains('?') || s.contains('#') || s.contains('@') {
        return Err(CoreError::Validation(
            "Site pattern must not include query strings, fragments, or credentials".into(),
        ));
    }

    if let Some((scheme, rest)) = s.split_once("://") {
        if !scheme.eq_ignore_ascii_case("https") {
            return Err(CoreError::Validation(format!(
                "Only https:// sites are supported (got '{scheme}://')"
            )));
        }
        s = rest;
    }

    if let Some(wildcard_rest) = s.strip_prefix("*.") {
        if wildcard_rest.contains('*') || wildcard_rest.contains('/') {
            return Err(CoreError::Validation(
                "Wildcard patterns must be of the form '*.domain.tld' without paths or extra '*'"
                    .into(),
            ));
        }
        let parsed = Url::parse(&format!("https://{wildcard_rest}/"))
            .map_err(|_| CoreError::Validation(format!("Invalid wildcard host '*.{wildcard_rest}'")))?;
        let Host::Domain(dom) = parsed.host().ok_or_else(|| {
            CoreError::Validation("Wildcard pattern must specify a domain name".into())
        })? else {
            return Err(CoreError::Validation(
                "Wildcard pattern cannot be an IP address".into(),
            ));
        };
        let clean = dom.trim_end_matches('.').to_ascii_lowercase();
        let labels: Vec<&str> = clean.split('.').filter(|l| !l.is_empty()).collect();
        if labels.len() < 2 || is_blocked_hostname(&clean) {
            return Err(CoreError::Validation(format!(
                "Wildcard '*.{clean}' is too broad or targets a local domain (use e.g. '*.github.com')"
            )));
        }
        return Ok(format!("*.{clean}"));
    }

    if s.contains('*') {
        return Err(CoreError::Validation(
            "Wildcards are only supported as a leading subdomain prefix ('*.domain.tld')".into(),
        ));
    }

    let synthetic = format!("https://{s}");
    let target = parse_and_validate_https_url(&synthetic)?;
    let path_trimmed = target.path.trim_end_matches('/');
    if path_trimmed.is_empty() {
        Ok(target.host)
    } else {
        Ok(format!("{}{path_trimmed}/", target.host))
    }
}

pub fn pattern_matches_target(pattern: &str, target: &ParsedWebTarget) -> bool {
    if let Some(base) = pattern.strip_prefix("*.") {
        return target.host == base
            || (target.host.len() > base.len() + 1
                && target.host.ends_with(base)
                && target.host.as_bytes()[target.host.len() - base.len() - 1] == b'.');
    }

    if let Some((pat_host, rest)) = pattern.split_once('/') {
        if target.host != pat_host {
            return false;
        }
        let pat_path = format!("/{rest}");
        let pat_trimmed = pat_path.trim_end_matches('/');
        return target.path == pat_trimmed || target.path.starts_with(&pat_path);
    }

    target.host == pattern
}

/// Evaluate rules with strict Deny-Wins precedence:
/// 1. Any matching `Deny` rule -> `Denied`
/// 2. Any matching `Allow` rule -> `Allowed`
/// 3. Otherwise -> `Unmatched` (prompts Permission Gate)
pub fn evaluate_web_rules(
    target: &ParsedWebTarget,
    rules: &[WebPermissionRuleRecord],
) -> WebRuleMatch {
    for r in rules.iter().filter(|r| r.action == WebRuleAction::Deny) {
        if pattern_matches_target(&r.pattern, target) {
            return WebRuleMatch::Denied {
                pattern: r.pattern.clone(),
            };
        }
    }
    for r in rules.iter().filter(|r| r.action == WebRuleAction::Allow) {
        if pattern_matches_target(&r.pattern, target) {
            return WebRuleMatch::Allowed {
                pattern: r.pattern.clone(),
            };
        }
    }
    WebRuleMatch::Unmatched
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_rule(action: WebRuleAction, pattern: &str) -> WebPermissionRuleRecord {
        WebPermissionRuleRecord {
            id: "r1".into(),
            workspace_id: None,
            action,
            pattern: normalize_web_pattern(pattern).unwrap(),
            created_at: String::new(),
        }
    }

    #[test]
    fn enforces_https_only_and_blocks_ssrf_and_local_hosts() {
        assert!(parse_and_validate_https_url("http://docs.rs").is_err());
        assert!(parse_and_validate_https_url("file:///etc/passwd").is_err());
        assert!(parse_and_validate_https_url("https://user:pass@docs.rs").is_err());
        assert!(parse_and_validate_https_url("https://localhost/api").is_err());
        assert!(parse_and_validate_https_url("https://127.0.0.1/").is_err());
        assert!(parse_and_validate_https_url("https://169.254.169.254/latest/meta-data/").is_err());
        assert!(parse_and_validate_https_url("https://10.0.0.1/").is_err());
        assert!(parse_and_validate_https_url("https://[::ffff:127.0.0.1]/").is_err());
        assert!(parse_and_validate_https_url("https://[fe80::1]/").is_err());
        assert!(parse_and_validate_https_url("https://metadata.google.internal/").is_err());

        let ok = parse_and_validate_https_url("https://DOCS.RS:443/reqwest/latest/").unwrap();
        assert_eq!(ok.host, "docs.rs");
        assert_eq!(ok.port, 443);
        assert_eq!(ok.path, "/reqwest/latest/");
    }

    #[test]
    fn rejects_broad_wildcards_and_normalizes_patterns() {
        assert!(normalize_web_pattern("*").is_err());
        assert!(normalize_web_pattern("*.com").is_err());
        assert!(normalize_web_pattern("*.localhost").is_err());
        assert!(normalize_web_pattern("http://docs.rs").is_err());
        assert!(normalize_web_pattern("docs.rs?a=1").is_err());

        assert_eq!(normalize_web_pattern("https://DOCS.RS/").unwrap(), "docs.rs");
        assert_eq!(normalize_web_pattern("*.GitHub.com").unwrap(), "*.github.com");
        assert_eq!(
            normalize_web_pattern("https://github.com/rust-lang").unwrap(),
            "github.com/rust-lang/"
        );
    }

    #[test]
    fn matches_exact_wildcard_path_boundaries_and_deny_beats_allow() {
        let rules = vec![
            mk_rule(WebRuleAction::Allow, "*.github.com"),
            mk_rule(WebRuleAction::Deny, "gist.github.com"),
            mk_rule(WebRuleAction::Allow, "docs.rs/reqwest"),
        ];

        let allowed_sub = parse_and_validate_https_url("https://raw.github.com/a/b").unwrap();
        assert!(matches!(
            evaluate_web_rules(&allowed_sub, &rules),
            WebRuleMatch::Allowed { .. }
        ));

        // Deny wins over wildcard allow
        let denied_sub = parse_and_validate_https_url("https://gist.github.com/foo").unwrap();
        assert!(matches!(
            evaluate_web_rules(&denied_sub, &rules),
            WebRuleMatch::Denied { ref pattern } if pattern == "gist.github.com"
        ));

        // Suffix spoofing must NOT match
        let spoof = parse_and_validate_https_url("https://evilgithub.com/").unwrap();
        assert_eq!(evaluate_web_rules(&spoof, &rules), WebRuleMatch::Unmatched);

        // Path segment boundary: /reqwest matches, /reqwest-evil does NOT
        let ok_path = parse_and_validate_https_url("https://docs.rs/reqwest/0.12").unwrap();
        let bad_path = parse_and_validate_https_url("https://docs.rs/reqwest-evil/0.12").unwrap();
        assert!(matches!(
            evaluate_web_rules(&ok_path, &rules),
            WebRuleMatch::Allowed { .. }
        ));
        assert_eq!(evaluate_web_rules(&bad_path, &rules), WebRuleMatch::Unmatched);
    }
}
