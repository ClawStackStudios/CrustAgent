export const REASON_LABELS: Record<string, string> = {
  secure_command: 'Classifier Pause: Novel Terminal Command',
  secure_write: 'Default Mode: Workspace File Edit',
  outside_boundary: 'Classifier Pause: Outside Workspace Boundary',
  safety_floor: 'Hard Safety Floor Gate Triggered',
  protected_git_internal: 'Classifier Pause: Protected .git Internal Write',
  protected_customization: 'Classifier Pause: Protected .crustagent Customization',
  web_fetch: 'Classifier Pause: Outbound Web Request',
};

export function parseOption4Input(
  toolName: string,
  raw: string,
): Record<string, unknown> {
  const trimmed = raw.trim();
  const lower = trimmed.toLowerCase();
  for (const pfx of [
    'approve if path is under ',
    'allow if path is under ',
    'approve if path under ',
    'allow if path under ',
    'allow path ',
    'approve path ',
  ]) {
    if (lower.startsWith(pfx)) {
      const pattern = trimmed.slice(pfx.length).trim().replace(/^['"]|['"]$/g, '');
      if (pattern && !pattern.includes('*')) {
        return {
          kind: 'save_condition',
          tool_matcher: toolName,
          condition_kind: 'path_prefix',
          pattern,
          action: 'allow',
          description: `Allow ${toolName} under ${pattern}`,
          session_only: false,
        };
      }
    }
  }
  for (const pfx of ['allow command ', 'approve command ', 'allow ', 'approve ']) {
    if (lower.startsWith(pfx) && toolName === 'run_command') {
      const pattern = trimmed.slice(pfx.length).trim().replace(/^['"]|['"]$/g, '');
      if (pattern && pattern !== '*') {
        return {
          kind: 'save_condition',
          tool_matcher: toolName,
          condition_kind: 'command_prefix',
          pattern,
          action: 'allow',
          description: `Allow command prefix '${pattern}'`,
          session_only: false,
        };
      }
    }
  }
  return { kind: 'deny_with_guidance', guidance: trimmed };
}
