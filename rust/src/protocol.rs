use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplyKind {
    Text,
    Cmd,
    Tool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    pub kind: ReplyKind,
    pub body: String,
}

fn is_fence(line: &str) -> bool {
    let t = line.trim();
    if !t.starts_with("```") {
        return false;
    }
    let rest = &t[3..];
    rest.is_empty() || rest.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '+')
}

fn strip_code_fences(raw: &str) -> String {
    raw.lines()
        .filter(|line| !is_fence(line))
        .collect::<Vec<_>>()
        .join("\n")
}

fn strip_prefix_marker(line: &str) -> Option<(ReplyKind, String)> {
    let trimmed = line.trim_start();
    let markers: [(&str, ReplyKind); 14] = [
        ("CMD:", ReplyKind::Cmd),
        ("CMD：", ReplyKind::Cmd),
        ("【CMD】", ReplyKind::Cmd),
        ("[CMD]", ReplyKind::Cmd),
        ("TEXT:", ReplyKind::Text),
        ("TEXT：", ReplyKind::Text),
        ("【TEXT】", ReplyKind::Text),
        ("[TEXT]", ReplyKind::Text),
        ("TOOL:", ReplyKind::Tool),
        ("TOOL：", ReplyKind::Tool),
        ("【TOOL】", ReplyKind::Tool),
        ("[TOOL]", ReplyKind::Tool),
        ("cmd:", ReplyKind::Cmd),
        ("text:", ReplyKind::Text),
    ];
    let trimmed_lower = trimmed.to_ascii_lowercase();
    if trimmed_lower.starts_with("tool:") {
        return Some((ReplyKind::Tool, trimmed[5..].trim_start().to_string()));
    }
    for (marker, kind) in markers {
        if let Some(rest) = trimmed.strip_prefix(marker) {
            return Some((kind, rest.trim_start().to_string()));
        }
    }
    None
}

/// Does this one-liner plausibly run in a shell?
pub fn looks_like_command(cmd: &str) -> bool {
    let c = cmd.trim();
    if c.is_empty() {
        return false;
    }
    if ["|", ">", "<", "&&", "$(", "`"].iter().any(|p| c.contains(p)) {
        return true;
    }
    let first = c.split_whitespace().next().unwrap_or("");
    if first.is_empty() || first.chars().any(|ch| !ch.is_ascii_graphic() && ch != '_' && ch != '-' && ch != '.') {
        return false;
    }
    command_exists(first)
}

fn command_exists(name: &str) -> bool {
    if name.contains('/') {
        let p = Path::new(name);
        return is_executable(p);
    }
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let candidate = dir.join(name);
            if is_executable(&candidate) {
                return true;
            }
        }
    }
    false
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .map(|m| m.is_file() && (m.permissions().mode() & 0o111 != 0))
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}

/// Split a model reply into TEXT/CMD plus body.
pub fn parse_reply(raw: &str) -> Reply {
    let cleaned = strip_code_fences(raw);
    let lines: Vec<&str> = cleaned.lines().collect();
    let first = match lines.iter().find(|l| !l.trim().is_empty()) {
        Some(v) => ltrim_line(v),
        None => {
            return Reply {
                kind: ReplyKind::Text,
                body: String::new(),
            }
        }
    };

    if let Some((kind, rest)) = strip_prefix_marker(first) {
        let mut out = String::new();
        out.push_str(&rest);
        let first_idx = lines.iter().position(|l| l.trim() == first.trim()).unwrap_or(0);
        for line in &lines[first_idx + 1..] {
            out.push('\n');
            out.push_str(line);
        }
        return Reply {
            kind,
            body: out.trim().to_string(),
        };
    }

    let non_empty = lines.iter().filter(|l| !l.trim().is_empty()).count();
    let body = cleaned.trim().to_string();
    if non_empty > 1 {
        Reply {
            kind: ReplyKind::Text,
            body,
        }
    } else if looks_like_command(&body) {
        Reply {
            kind: ReplyKind::Cmd,
            body,
        }
    } else {
        Reply {
            kind: ReplyKind::Text,
            body,
        }
    }
}

/// Parse a `TOOL:` body as `<plugin>.<tool> <input...>`.
pub fn parse_tool_call(body: &str) -> Option<(String, String)> {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut parts = trimmed.splitn(2, char::is_whitespace);
    let spec = parts.next().unwrap_or("").trim();
    let input = parts.next().unwrap_or("").trim().to_string();
    let (plugin, tool) = spec.split_once('.')?;
    if plugin.is_empty() || tool.is_empty() {
        return None;
    }
    if !plugin
        .chars()
        .chain(tool.chars())
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return None;
    }
    Some((format!("{}.{}", plugin, tool), input))
}

fn ltrim_line(s: &str) -> &str {
    s.trim_start_matches([' ', '\t'])
}

/// Strip fences, comments, prompt echoes and blank lines; join with `&&`.
pub fn clean_cmd(raw: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for line in raw.lines() {
        if is_fence(line) {
            continue;
        }
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let t = t.strip_prefix("$ ").unwrap_or(t).trim().to_string();
        if !t.is_empty() {
            lines.push(t);
            if lines.len() >= 5 {
                break;
            }
        }
    }
    lines.join(" && ")
}

/// Conservative dangerous-command screen (mirrors the legacy Bash regex list).
pub fn is_dangerous(cmd: &str) -> bool {
    let lower = cmd.to_ascii_lowercase();
    let compact: String = lower.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.contains(":(){") || compact.contains(":(){:|:&};:") {
        return true;
    }

    let segments: Vec<&str> = lower
        .split(|c| c == ';' || c == '|' || c == '&' || c == '\n')
        .collect();
    for segment in segments {
        let tokens: Vec<&str> = segment.split_whitespace().collect();
        let mut idx = 0;
        while idx < tokens.len()
            && matches!(
                tokens[idx].rsplit('/').next().unwrap_or(tokens[idx]),
                "sudo" | "env" | "nohup" | "command" | "exec" | "xargs"
            )
        {
            idx += 1;
        }
        if idx >= tokens.len() {
            continue;
        }
        let base = tokens[idx].rsplit('/').next().unwrap_or(tokens[idx]);
        let rest = &tokens[idx + 1..];

        if matches!(base, "shutdown" | "reboot" | "poweroff" | "halt") {
            return true;
        }
        if base == "mkfs" || base.starts_with("mkfs.") {
            return true;
        }
        if base == "dd" && rest.iter().any(|t| t.starts_with("of=")) {
            return true;
        }
        if base == "rm" {
            for opt in rest {
                if opt.starts_with('-') {
                    let flag = opt.trim_start_matches('-');
                    if flag == "recursive"
                        || flag == "force"
                        || flag.contains('r')
                        || flag.contains('f')
                    {
                        return true;
                    }
                } else {
                    break;
                }
            }
        }
        if base == "chmod" {
            let mut recursive = false;
            let mut mode_777 = false;
            let mut root_target = false;
            for arg in rest {
                if arg.starts_with('-') && (arg.contains('r') || arg.eq(&"-recursive")) {
                    recursive = true;
                } else if *arg == "777" || *arg == "0777" {
                    mode_777 = true;
                } else if *arg == "/" || *arg == "/*" {
                    root_target = true;
                }
            }
            if recursive && mode_777 && root_target {
                return true;
            }
        }
        if base == "mv" {
            if let Some(src) = rest.first() {
                if src.starts_with('/') && rest.get(1).is_some() {
                    return true;
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_marker() {
        let r = parse_reply("TEXT: hello\nworld");
        assert_eq!(r.kind, ReplyKind::Text);
        assert_eq!(r.body, "hello\nworld");
    }

    #[test]
    fn cmd_marker_with_fence() {
        let r = parse_reply("```sh\nCMD: ls -la\n```");
        assert_eq!(r.kind, ReplyKind::Cmd);
        assert_eq!(r.body, "ls -la");
    }

    #[test]
    fn cjk_marker() {
        let r = parse_reply("【CMD】\n$ echo hi\n# comment\necho bye");
        assert_eq!(r.kind, ReplyKind::Cmd);
        assert_eq!(clean_cmd(&r.body), "echo hi && echo bye");
    }

    #[test]
    fn detects_danger() {
        assert!(is_dangerous("rm -rf /tmp/x"));
        assert!(is_dangerous("rm -fr ./build"));
        assert!(is_dangerous("sudo mkfs.ext4 /dev/sda1"));
        assert!(is_dangerous("dd if=/dev/zero of=/dev/sda"));
        assert!(is_dangerous("chmod -R 777 /"));
        assert!(is_dangerous(":(){ :|:& };:"));
        assert!(!is_dangerous("echo rm -rf is dangerous"));
        assert!(!is_dangerous("ls -la"));
    }

    #[test]
    fn tool_marker() {
        let r = parse_reply("TOOL: dsh.run 帮我总结 README");
        assert_eq!(r.kind, ReplyKind::Tool);
        let (spec, input) = parse_tool_call(&r.body).unwrap();
        assert_eq!(spec, "dsh.run");
        assert_eq!(input, "帮我总结 README");
        assert_eq!(parse_tool_call("no-dot"), None);
        assert_eq!(parse_tool_call("../x.y"), None);
        let r = parse_reply("```text\n【TOOL】 hello.greet Bob\n```");
        assert_eq!(r.kind, ReplyKind::Tool);
    }

    #[test]
    fn single_line_command() {
        let r = parse_reply("echo hello");
        assert_eq!(r.kind, ReplyKind::Cmd);
        assert_eq!(r.body, "echo hello");
        let r = parse_reply("just a normal sentence");
        assert_eq!(r.kind, ReplyKind::Text);
    }
}