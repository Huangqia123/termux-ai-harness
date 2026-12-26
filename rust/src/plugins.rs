//! Plugin engine for Termux AI Harness 2.1.5 — "everything is a plugin".
//!
//! Plugins can contribute tools, skill files and extra system-prompt text.
//! Two plugin kinds are supported:
//!   * `native` — a `plugin.json` manifest plus a shell command per tool
//!   * `dsh`    — a bridge to DeepSeek Harness (dsh) profiles and their Cordis plugins
//!
//! The built-in `dsh` plugin is always available and exposes `dsh.run` / `dsh.list`.

use std::env;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::http;

pub const DEFAULT_MARKET_URL: &str =
    "https://huangqia123.github.io/termux-ai-harness/plugins/market.json";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ToolSpec {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub timeout: Option<u64>,
    #[serde(default)]
    pub confirm: Option<bool>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DshConfig {
    #[serde(default)]
    pub profile: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PluginManifest {
    pub name: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_kind", rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub homepage: String,
    #[serde(default)]
    pub tools: Vec<ToolSpec>,
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub prompt: Option<String>,
    #[serde(default)]
    pub dsh: Option<DshConfig>,
    #[serde(default)]
    pub source: Option<String>,
}

fn default_version() -> String {
    "0.0.0".to_string()
}
fn default_kind() -> String {
    "native".to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MarketEntry {
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default, rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub package: Option<String>,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub builtin: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MarketIndex {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub updated: String,
    #[serde(default)]
    pub plugins: Vec<MarketEntry>,
}

#[derive(Clone, Debug)]
pub struct Plugin {
    pub manifest: PluginManifest,
    pub dir: Option<PathBuf>,
    pub builtin: bool,
    pub disabled: bool,
}

#[derive(Clone, Debug)]
pub struct ToolOutput {
    pub success: bool,
    pub code: i32,
    pub output: String,
}

pub struct PluginManager {
    pub home: PathBuf,
    pub plugins_dir: PathBuf,
    pub market_file: PathBuf,
}

impl PluginManager {
    pub fn new() -> Self {
        let home = env::var_os("TAIH_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home_dir().join(".termux-ai-harness"));
        let plugins_dir = home.join("plugins");
        let market_file = home.join("market.json");
        Self {
            home,
            plugins_dir,
            market_file,
        }
    }

    pub fn ensure_dirs(&self) {
        let _ = fs::create_dir_all(&self.plugins_dir);
    }

    pub fn builtin_dsh() -> Plugin {
        let tools = vec![
            ToolSpec {
                name: "run".to_string(),
                description: "Run a task through DeepSeek Harness (dsh) using the plugins installed in a DSH profile. Input is the task text, or JSON {\"prompt\":\"...\",\"profile\":\"headless\",\"permission_mode\":\"workspace-write\"}.".to_string(),
                command: None,
                timeout: Some(300),
                confirm: Some(true),
            },
            ToolSpec {
                name: "list".to_string(),
                description: "List plugins installed in the selected DSH profile. Input is optional JSON {\"profile\":\"headless\"}.".to_string(),
                command: None,
                timeout: Some(60),
                confirm: Some(false),
            },
        ];
        Plugin {
            manifest: PluginManifest {
                name: "dsh".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
                description:
                    "DeepSeek Harness bridge — use DSH (Cordis) plugins installed in a dsh profile"
                        .to_string(),
                kind: "dsh".to_string(),
                author: "Huangqia123".to_string(),
                homepage: "https://github.com/deepseek-ai/deepseek-harness".to_string(),
                tools,
                skills: vec![],
                prompt: Some(
                    "The `dsh.run` plugin tool delegates a task to DeepSeek Harness (dsh), which loads whichever DSH/Cordis plugins are installed in the selected dsh profile."
                        .to_string(),
                ),
                dsh: Some(DshConfig { profile: None }),
                source: Some("builtin".to_string()),
            },
            dir: None,
            builtin: true,
            disabled: false,
        }
    }

    pub fn all(&self) -> Vec<Plugin> {
        let mut out = vec![Self::builtin_dsh()];
        if let Ok(entries) = fs::read_dir(&self.plugins_dir) {
            let mut dirs: Vec<PathBuf> = entries
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect();
            dirs.sort();
            for dir in dirs {
                let manifest_path = dir.join("plugin.json");
                let text = match fs::read_to_string(&manifest_path) {
                    Ok(t) => t,
                    Err(_) => continue,
                };
                let manifest: PluginManifest = match serde_json::from_str(&text) {
                    Ok(m) => m,
                    Err(_) => continue,
                };
                if manifest.name.trim().is_empty() {
                    continue;
                }
                let disabled = dir.join(".disabled").exists();
                out.push(Plugin {
                    manifest,
                    dir: Some(dir),
                    builtin: false,
                    disabled,
                });
            }
        }
        out
    }

    pub fn enabled(&self) -> Vec<Plugin> {
        self.all().into_iter().filter(|p| !p.disabled).collect()
    }

    pub fn find(&self, name: &str) -> Option<Plugin> {
        self.all().into_iter().find(|p| p.manifest.name == name)
    }

    pub fn find_tool(&self, plugin: &str, tool: &str) -> Option<(Plugin, ToolSpec)> {
        let p = self.find(plugin)?;
        if p.disabled {
            return None;
        }
        p.manifest
            .tools
            .iter()
            .find(|t| t.name == tool)
            .cloned()
            .map(|t| (p, t))
    }

    // ---------- prompt / skills ----------

    pub fn chat_prompt_addon(&self) -> String {
        self.prompt_addon(false)
    }

    pub fn agent_prompt_addon(&self) -> String {
        self.prompt_addon(true)
    }

    fn prompt_addon(&self, include_tools: bool) -> String {
        let mut blocks: Vec<String> = Vec::new();
        for p in self.enabled() {
            if let Some(prompt) = &p.manifest.prompt {
                if !prompt.trim().is_empty() {
                    blocks.push(format!("[plugin:{}]\n{}", p.manifest.name, prompt.trim()));
                }
            }
            if let Some(dir) = &p.dir {
                for rel in &p.manifest.skills {
                    if !safe_relative(rel) {
                        continue;
                    }
                    let path = dir.join(rel);
                    if let Ok(text) = fs::read_to_string(&path) {
                        if !text.trim().is_empty() {
                            blocks.push(format!(
                                "[skill:{}:{}]\n{}",
                                p.manifest.name,
                                rel,
                                text.trim()
                            ));
                        }
                    }
                }
            }
        }
        if include_tools {
            let mut tool_lines = Vec::new();
            for p in self.enabled() {
                for t in &p.manifest.tools {
                    tool_lines.push(format!(
                        "- {}.{}: {}",
                        p.manifest.name,
                        t.name,
                        t.description.trim()
                    ));
                }
            }
            if !tool_lines.is_empty() {
                blocks.push(format!(
                    "## Plugin tools (everything is a plugin)\nYou may call a plugin tool by replying with exactly one line:\nTOOL: <plugin>.<tool> <input>\nRules:\n- Use TOOL only when a listed plugin tool is genuinely needed.\n- Input is passed as plain text (or JSON if the tool description says so).\n- Never invent a plugin name or tool name.\nAvailable plugin tools:\n{}",
                    tool_lines.join("\n")
                ));
            }
        }
        if blocks.is_empty() {
            String::new()
        } else {
            format!("\n\n{}", blocks.join("\n\n"))
        }
    }

    // ---------- marketplace ----------

    pub fn market(&self, refresh: bool) -> Result<MarketIndex, String> {
        if !refresh {
            if let Ok(text) = fs::read_to_string(&self.market_file) {
                if let Ok(idx) = serde_json::from_str::<MarketIndex>(&text) {
                    return Ok(idx);
                }
            }
        }
        let url = env::var("TAIH_MARKET_URL")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_MARKET_URL.to_string());
        match self.fetch_market(&url) {
            Ok((text, idx)) => {
                let _ = fs::write(&self.market_file, text);
                Ok(idx)
            }
            Err(e) => {
                if let Ok(text) = fs::read_to_string(&self.market_file) {
                    if let Ok(idx) = serde_json::from_str::<MarketIndex>(&text) {
                        return Ok(idx);
                    }
                }
                if url == DEFAULT_MARKET_URL {
                    let idx = builtin_market();
                    let _ = fs::write(
                        &self.market_file,
                        serde_json::to_string_pretty(&idx).unwrap_or_default(),
                    );
                    return Ok(idx);
                }
                Err(format!("market refresh failed ({}): {}", url, e))
            }
        }
    }

    fn fetch_market(&self, url: &str) -> Result<(String, MarketIndex), String> {
        let text = fetch_text(url, 20)?;
        let idx: MarketIndex = serde_json::from_str(&text)
            .map_err(|e| format!("invalid market JSON from {}: {}", url, e))?;
        Ok((text, idx))
    }

    pub fn search_market(&self, keyword: &str) -> Result<Vec<MarketEntry>, String> {
        let idx = self.market(false)?;
        let kw = keyword.to_ascii_lowercase();
        Ok(idx
            .plugins
            .into_iter()
            .filter(|e| {
                kw.is_empty()
                    || e.name.to_ascii_lowercase().contains(&kw)
                    || e.description.to_ascii_lowercase().contains(&kw)
                    || e.package
                        .as_deref()
                        .unwrap_or("")
                        .to_ascii_lowercase()
                        .contains(&kw)
                    || e.tags.iter().any(|t| t.to_ascii_lowercase().contains(&kw))
            })
            .collect())
    }

    // ---------- install / remove / enable ----------

    pub fn install(&self, spec: &str, profile: &str) -> Result<String, String> {
        self.ensure_dirs();
        let trimmed = spec.trim();
        if trimmed.is_empty() {
            return Err("install requires a plugin name, path or URL".to_string());
        }
        if let Some(pkg) = trimmed.strip_prefix("dsh:") {
            return self.dsh_add(profile, pkg.trim());
        }
        // Local directory or plugin.json file.
        let path = Path::new(trimmed);
        if path.is_dir() {
            if !path.join("plugin.json").exists() {
                return Err(format!("{} has no plugin.json", trimmed));
            }
            return self.install_local_dir(path);
        }
        if path.is_file() && trimmed.ends_with(".json") {
            let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
            return self.install_manifest_text(trimmed, &text);
        }
        if trimmed.starts_with("http://")
            || trimmed.starts_with("https://")
            || trimmed.starts_with("file://")
        {
            return self.install_from_url(None, trimmed, profile);
        }
        // Marketplace entry.
        let market = self.market(false)?;
        if let Some(entry) = market.plugins.into_iter().find(|e| e.name == trimmed) {
            if entry.builtin || entry.name == "dsh" {
                return Ok(format!("{} is built in; nothing to install", entry.name));
            }
            if entry.kind == "dsh" {
                let pkg = entry
                    .package
                    .ok_or_else(|| format!("market entry {} has no package", entry.name))?;
                return self.dsh_add(profile, &pkg);
            }
            let url = entry
                .url
                .ok_or_else(|| format!("market entry {} has no url", entry.name))?;
            return self.install_from_url(Some(&entry.name), &url, profile);
        }
        Err(format!(
            "unknown plugin '{}': not a local path and not in the marketplace (try `plugin market --refresh`)",
            trimmed
        ))
    }

    fn install_local_dir(&self, path: &Path) -> Result<String, String> {
        let text = fs::read_to_string(path.join("plugin.json")).map_err(|e| e.to_string())?;
        let manifest: PluginManifest =
            serde_json::from_str(&text).map_err(|e| format!("invalid plugin.json: {}", e))?;
        validate_name(&manifest.name)?;
        if manifest.name == "dsh" {
            return Err("the name 'dsh' is reserved for the built-in bridge".to_string());
        }
        let dest = self.plugins_dir.join(&manifest.name);
        if dest.exists() {
            return Err(format!(
                "plugin '{}' is already installed at {} (remove it first)",
                manifest.name,
                dest.display()
            ));
        }
        copy_dir(path, &dest)?;
        Ok(format!(
            "installed {} {} -> {}",
            manifest.name,
            manifest.version,
            dest.display()
        ))
    }

    fn install_manifest_text(&self, origin: &str, text: &str) -> Result<String, String> {
        let manifest: PluginManifest =
            serde_json::from_str(text).map_err(|e| format!("invalid plugin.json: {}", e))?;
        validate_name(&manifest.name)?;
        if manifest.name == "dsh" {
            return Err("the name 'dsh' is reserved for the built-in bridge".to_string());
        }
        let dest = self.plugins_dir.join(&manifest.name);
        if dest.exists() {
            return Err(format!("plugin '{}' is already installed", manifest.name));
        }
        fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
        fs::write(dest.join("plugin.json"), text).map_err(|e| e.to_string())?;
        let _ = origin;
        Ok(format!(
            "installed {} {} -> {}",
            manifest.name,
            manifest.version,
            dest.display()
        ))
    }

    fn install_from_url(
        &self,
        expected_name: Option<&str>,
        url: &str,
        profile: &str,
    ) -> Result<String, String> {
        let bytes = fetch_bytes(url, 60)?;
        if url.ends_with(".json") || looks_like_json(&bytes) {
            let text = String::from_utf8_lossy(&bytes).into_owned();
            let manifest: PluginManifest = serde_json::from_str(&text)
                .map_err(|e| format!("invalid plugin manifest at {}: {}", url, e))?;
            if let Some(name) = expected_name {
                if manifest.name != name {
                    return Err(format!(
                        "manifest name '{}' does not match market entry '{}'",
                        manifest.name, name
                    ));
                }
            }
            return self.install_manifest_text(url, &text);
        }
        // Archive (.tar.gz / .tgz)
        if !(url.ends_with(".tar.gz") || url.ends_with(".tgz")) {
            return Err(format!(
                "unsupported plugin artifact at {} (expected .json or .tar.gz)",
                url
            ));
        }
        let name = expected_name.unwrap_or("plugin").to_string();
        validate_name(&name)?;
        if name == "dsh" {
            return Err("the name 'dsh' is reserved".to_string());
        }
        let dest = self.plugins_dir.join(&name);
        if dest.exists() {
            return Err(format!("plugin '{}' is already installed", name));
        }
        fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
        let tmp = env::temp_dir().join(format!("taih-plugin-{}.tar.gz", std::process::id()));
        fs::write(&tmp, &bytes).map_err(|e| e.to_string())?;
        let status = Command::new("tar")
            .arg("-xzf")
            .arg(&tmp)
            .arg("-C")
            .arg(&dest)
            .status();
        let _ = fs::remove_file(&tmp);
        match status {
            Ok(s) if s.success() => {}
            Ok(s) => {
                let _ = fs::remove_dir_all(&dest);
                return Err(format!("tar exited with {}", s));
            }
            Err(e) => {
                let _ = fs::remove_dir_all(&dest);
                return Err(format!("failed to run tar: {}", e));
            }
        }
        let manifest_path = dest.join("plugin.json");
        let text = match fs::read_to_string(&manifest_path) {
            Ok(t) => t,
            Err(_) => {
                let _ = fs::remove_dir_all(&dest);
                return Err("archive has no plugin.json at its root".to_string());
            }
        };
        let manifest: PluginManifest =
            serde_json::from_str(&text).map_err(|e| format!("invalid plugin.json: {}", e))?;
        validate_name(&manifest.name)?;
        if let Some(expected) = expected_name {
            if manifest.name != expected {
                let _ = fs::remove_dir_all(&dest);
                return Err(format!(
                    "archive plugin name '{}' does not match market entry '{}'",
                    manifest.name, expected
                ));
            }
        }
        if manifest.name != name {
            let final_dest = self.plugins_dir.join(&manifest.name);
            if final_dest.exists() {
                let _ = fs::remove_dir_all(&dest);
                return Err(format!("plugin '{}' already exists", manifest.name));
            }
            fs::rename(&dest, &final_dest).map_err(|e| e.to_string())?;
            return Ok(format!(
                "installed {} {} -> {}",
                manifest.name,
                manifest.version,
                final_dest.display()
            ));
        }
        let _ = profile;
        Ok(format!(
            "installed {} {} -> {}",
            manifest.name,
            manifest.version,
            dest.display()
        ))
    }

    pub fn remove(&self, name: &str) -> Result<String, String> {
        validate_name(name)?;
        if name == "dsh" {
            return Err("cannot remove the built-in dsh bridge".to_string());
        }
        let dir = self.plugins_dir.join(name);
        if !dir.is_dir() {
            return Err(format!("plugin '{}' is not installed", name));
        }
        fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
        Ok(format!("removed {}", name))
    }

    pub fn disable(&self, name: &str) -> Result<String, String> {
        validate_name(name)?;
        if name == "dsh" {
            return Err("cannot disable the built-in dsh bridge".to_string());
        }
        let dir = self.plugins_dir.join(name);
        if !dir.is_dir() {
            return Err(format!("plugin '{}' is not installed", name));
        }
        fs::write(dir.join(".disabled"), b"disabled\n").map_err(|e| e.to_string())?;
        Ok(format!("disabled {}", name))
    }

    pub fn enable(&self, name: &str) -> Result<String, String> {
        validate_name(name)?;
        let dir = self.plugins_dir.join(name);
        if !dir.is_dir() {
            return Err(format!("plugin '{}' is not installed", name));
        }
        match fs::remove_file(dir.join(".disabled")) {
            Ok(_) => Ok(format!("enabled {}", name)),
            Err(_) => Ok(format!("{} is already enabled", name)),
        }
    }

    // ---------- executing native plugins ----------

    pub fn run_tool(&self, plugin: &str, tool: &str, input: &str) -> Result<ToolOutput, String> {
        let (p, spec) = self
            .find_tool(plugin, tool)
            .ok_or_else(|| format!("plugin tool '{}.{}' not found", plugin, tool))?;
        match p.manifest.kind.as_str() {
            "dsh" => self.run_dsh_tool(&p, &spec, input),
            _ => self.run_native_tool(&p, &spec, input),
        }
    }

    fn run_native_tool(
        &self,
        plugin: &Plugin,
        tool: &ToolSpec,
        input: &str,
    ) -> Result<ToolOutput, String> {
        let command = tool
            .command
            .as_deref()
            .ok_or_else(|| format!("native tool {}.{} has no command", plugin.manifest.name, tool.name))?
            .replace("{input}", input);
        let dir = plugin.dir.clone().unwrap_or_else(|| self.plugins_dir.clone());
        let timeout = Duration::from_secs(tool.timeout.unwrap_or(60));
        let mut cmd = shell_command(&command);
        cmd.env("TAIH_INPUT", input);
        cmd.env("TAIH_PLUGIN", &plugin.manifest.name);
        cmd.env("TAIH_PLUGIN_DIR", &dir);
        cmd.env("TAIH_HOME", &self.home);
        cmd.current_dir(&dir);
        let res = run_process(cmd, Some(input), timeout)?;
        Ok(ToolOutput {
            success: res.code == 0,
            code: res.code,
            output: res.output,
        })
    }

    // ---------- DSH bridge ----------

    pub fn dsh_profile(&self, plugin: &Plugin, explicit: Option<&str>) -> String {
        if let Some(p) = explicit.filter(|s| !s.trim().is_empty()) {
            return p.trim().to_string();
        }
        if let Some(p) = plugin
            .manifest
            .dsh
            .as_ref()
            .and_then(|d| d.profile.as_deref())
            .filter(|s| !s.trim().is_empty())
        {
            return p.trim().to_string();
        }
        for key in ["TAIH_DSH_PROFILE", "DSH_PROFILE"] {
            if let Ok(v) = env::var(key) {
                if !v.trim().is_empty() {
                    return v.trim().to_string();
                }
            }
        }
        "headless".to_string()
    }

    pub fn dsh_bin() -> Result<(String, Vec<String>), String> {
        if let Ok(v) = env::var("DSH_BIN") {
            let mut parts = v.split_whitespace();
            if let Some(prog) = parts.next() {
                return Ok((prog.to_string(), parts.map(|s| s.to_string()).collect()));
            }
        }
        if command_available("dsh", &["--version"]) {
            return Ok(("dsh".to_string(), Vec::new()));
        }
        let mut js_candidates: Vec<PathBuf> = Vec::new();
        if let Ok(v) = env::var("DSH_JS") {
            js_candidates.push(PathBuf::from(v));
        }
        js_candidates.push(
            PathBuf::from("node_modules/@deepseek-ai/dsh/lib/bin.js"),
        );
        js_candidates.push(
            PathBuf::from(env::var_os("HOME").unwrap_or_default())
                .join("node_modules/@deepseek-ai/dsh/lib/bin.js"),
        );
        js_candidates.push(
            PathBuf::from(env::var_os("HOME").unwrap_or_default())
                .join(".npm/_npx/dsh/node_modules/@deepseek-ai/dsh/lib/bin.js"),
        );
        if command_available("node", &["--version"]) {
            for cand in js_candidates {
                if cand.is_file() {
                    return Ok((
                        "node".to_string(),
                        vec![cand.to_string_lossy().into_owned()],
                    ));
                }
            }
        }
        if command_available("npx", &["--version"]) {
            return Ok((
                "npx".to_string(),
                vec!["-y".to_string(), "@deepseek-ai/dsh".to_string()],
            ));
        }
        Err("DeepSeek Harness CLI not found. Install it with `npm i -g @deepseek-ai/dsh` (Node 24+), or set DSH_BIN=/path/to/dsh (or DSH_JS=/path/to/bin.js).".to_string())
    }

    fn dsh_exec(
        &self,
        args: &[String],
        stdin_data: Option<&str>,
        timeout: Duration,
    ) -> Result<ToolOutput, String> {
        let (prog, prefix) = Self::dsh_bin()?;
        let mut cmd = Command::new(&prog);
        cmd.args(&prefix);
        cmd.args(args);
        let res = run_process(cmd, stdin_data, timeout)?;
        Ok(ToolOutput {
            success: res.code == 0,
            code: res.code,
            output: res.output,
        })
    }

    pub fn dsh_version(&self) -> Result<String, String> {
        let out = self.dsh_exec(&["--version".to_string()], None, Duration::from_secs(15))?;
        if out.success {
            Ok(out.output.trim().to_string())
        } else {
            Err(out.output.trim().to_string())
        }
    }

    pub fn dsh_list(&self, profile: &str) -> Result<ToolOutput, String> {
        let out = self.dsh_exec(
            &[
                "plugin".to_string(),
                "--profile".to_string(),
                profile.to_string(),
                "list".to_string(),
                "--depth".to_string(),
                "0".to_string(),
            ],
            None,
            Duration::from_secs(120),
        )?;
        if out.success && !out.output.trim().is_empty() {
            return Ok(out);
        }
        // pnpm prints nothing when there are no dependencies; read the profile manifest
        // directly so the operator gets a definitive answer.
        let dsh_home = env::var_os("DSH_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home_dir().join(".dsh"));
        let pkg_path = dsh_home.join("profiles").join(profile).join("package.json");
        let mut text = format!("profile: {}\n", profile);
        if let Ok(pkg_text) = fs::read_to_string(&pkg_path) {
            if let Ok(v) = serde_json::from_str::<Value>(&pkg_text) {
                let deps = v.get("dependencies").and_then(|d| d.as_object());
                let count = deps.map(|d| d.len()).unwrap_or(0);
                if count == 0 {
                    text.push_str("no plugins installed in this dsh profile\n");
                    text.push_str("hint: termuxai plugin dsh add <npm-package> --profile <profile>\n");
                } else if let Some(deps) = deps {
                    text.push_str("plugins:\n");
                    for (name, ver) in deps {
                        let ver = ver.as_str().unwrap_or("");
                        text.push_str(&format!("  - {} {}\n", name, ver));
                    }
                }
            }
        } else {
            text.push_str(&format!(
                "profile directory not found: {}\n",
                pkg_path.display()
            ));
        }
        Ok(ToolOutput {
            success: out.success,
            code: out.code,
            output: text,
        })
    }

    pub fn dsh_add(&self, profile: &str, package: &str) -> Result<String, String> {
        let out = self.dsh_exec(
            &[
                "plugin".to_string(),
                "--profile".to_string(),
                profile.to_string(),
                "add".to_string(),
                package.to_string(),
            ],
            None,
            Duration::from_secs(300),
        )?;
        if out.success {
            Ok(format!(
                "DeepSeek Harness: installed {} into dsh profile '{}'\n{}",
                package,
                profile,
                out.output.trim()
            ))
        } else {
            Err(format!(
                "dsh plugin add failed (exit {}):\n{}",
                out.code,
                out.output.trim()
            ))
        }
    }

    pub fn dsh_remove(&self, profile: &str, package: &str) -> Result<ToolOutput, String> {
        self.dsh_exec(
            &[
                "plugin".to_string(),
                "--profile".to_string(),
                profile.to_string(),
                "remove".to_string(),
                package.to_string(),
            ],
            None,
            Duration::from_secs(180),
        )
    }

    pub fn dsh_run(&self, profile: &str, prompt: &str, permission_mode: Option<&str>) -> Result<ToolOutput, String> {
        let mut args = vec!["--profile".to_string(), profile.to_string()];
        if let Some(mode) = permission_mode.filter(|m| !m.trim().is_empty()) {
            args.push("--permission-mode".to_string());
            args.push(mode.trim().to_string());
        }
        // Use `-` so the task is read from stdin (avoids argv length limits).
        args.push("-".to_string());
        self.dsh_exec(&args, Some(prompt), Duration::from_secs(300))
    }

    fn run_dsh_tool(
        &self,
        plugin: &Plugin,
        tool: &ToolSpec,
        input: &str,
    ) -> Result<ToolOutput, String> {
        let (prompt, profile, permission_mode) = parse_dsh_input(input);
        let profile = self.dsh_profile(plugin, profile.as_deref());
        match tool.name.as_str() {
            "run" => {
                if prompt.trim().is_empty() {
                    return Err("dsh.run requires a non-empty task prompt".to_string());
                }
                self.dsh_run(&profile, &prompt, permission_mode.as_deref())
            }
            "list" => self.dsh_list(&profile),
            other => Err(format!("unknown dsh tool '{}'", other)),
        }
    }
}

fn parse_dsh_input(input: &str) -> (String, Option<String>, Option<String>) {
    let trimmed = input.trim();
    if trimmed.starts_with('{') {
        if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
            let prompt = v
                .get("prompt")
                .or_else(|| v.get("task"))
                .or_else(|| v.get("input"))
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let profile = v
                .get("profile")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string());
            let mode = v
                .get("permission_mode")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string());
            return (prompt, profile, mode);
        }
    }
    (trimmed.to_string(), None, None)
}

// ---------- CLI ----------

pub fn cli(args: &[String]) -> i32 {
    let mgr = PluginManager::new();
    mgr.ensure_dirs();
    if args.is_empty() || matches!(args[0].as_str(), "help" | "-h" | "--help") {
        print_help();
        return 0;
    }
    let mut i = 0;
    let cmd = args[0].as_str();
    // allow global --profile for dsh-related commands
    let mut profile = mgr.dsh_profile(&PluginManager::builtin_dsh(), None);
    let mut rest: Vec<String> = Vec::new();
    i += 1;
    while i < args.len() {
        if args[i] == "--profile" || args[i] == "-p" {
            i += 1;
            if let Some(v) = args.get(i) {
                profile = v.clone();
            }
        } else {
            rest.push(args[i].clone());
        }
        i += 1;
    }

    match cmd {
        "list" | "ls" => cmd_list(&mgr),
        "info" | "show" => {
            if let Some(name) = rest.first() {
                cmd_info(&mgr, name)
            } else {
                eprintln!("usage: termuxai plugin info <name>");
                2
            }
        }
        "install" | "add" => {
            if rest.is_empty() {
                eprintln!("usage: termuxai plugin install <name|path|url|dsh:package>");
                return 2;
            }
            match mgr.install(&rest[0], &profile) {
                Ok(msg) => {
                    println!("{}", msg);
                    0
                }
                Err(e) => {
                    eprintln!("error: {}", e);
                    1
                }
            }
        }
        "remove" | "rm" | "uninstall" => {
            if let Some(name) = rest.first() {
                match mgr.remove(name) {
                    Ok(msg) => {
                        println!("{}", msg);
                        0
                    }
                    Err(e) => {
                        eprintln!("error: {}", e);
                        1
                    }
                }
            } else {
                eprintln!("usage: termuxai plugin remove <name>");
                2
            }
        }
        "enable" => match rest.first() {
            Some(name) => match mgr.enable(name) {
                Ok(m) => {
                    println!("{}", m);
                    0
                }
                Err(e) => {
                    eprintln!("error: {}", e);
                    1
                }
            },
            None => {
                eprintln!("usage: termuxai plugin enable <name>");
                2
            }
        },
        "disable" => match rest.first() {
            Some(name) => match mgr.disable(name) {
                Ok(m) => {
                    println!("{}", m);
                    0
                }
                Err(e) => {
                    eprintln!("error: {}", e);
                    1
                }
            },
            None => {
                eprintln!("usage: termuxai plugin disable <name>");
                2
            }
        },
        "run" => cmd_run(&mgr, &rest),
        "market" | "search" => cmd_market(&mgr, &rest),
        "dsh" => cmd_dsh(&mgr, &rest, &profile),
        "path" => {
            println!("{}", mgr.plugins_dir.display());
            0
        }
        other => {
            eprintln!("error: unknown plugin command '{}'", other);
            print_help();
            2
        }
    }
}

fn print_help() {
    println!("termuxai plugin — 万物皆插件 / plugin manager");
    println!();
    println!("USAGE:");
    println!("  termuxai plugin list                      list installed plugins");
    println!("  termuxai plugin info <name>               show manifest details");
    println!("  termuxai plugin install <spec>            install from marketplace, local path, URL or dsh:<npm-pkg>");
    println!("  termuxai plugin remove <name>             uninstall a plugin");
    println!("  termuxai plugin enable|disable <name>     toggle a plugin");
    println!("  termuxai plugin run <plugin>.<tool> [in]  run a plugin tool");
    println!("  termuxai plugin market [--refresh] [kw]   browse/search our plugin marketplace");
    println!("  termuxai plugin dsh <cmd> [--profile P]   DeepSeek Harness bridge:");
    println!("      status | list | add <pkg> | remove <pkg> | run <prompt>");
    println!("  termuxai plugin path                      show plugins directory");
}

fn cmd_list(mgr: &PluginManager) -> i32 {
    let all = mgr.all();
    println!("{:<14} {:<10} {:<8} {:<10} {}", "NAME", "VERSION", "TYPE", "STATUS", "DESCRIPTION");
    for p in all {
        let status = if p.disabled { "disabled" } else { "enabled" };
        let kind = if p.builtin { format!("{}*", p.manifest.kind) } else { p.manifest.kind.clone() };
        println!(
            "{:<14} {:<10} {:<8} {:<10} {}",
            p.manifest.name,
            p.manifest.version,
            kind,
            status,
            p.manifest.description
        );
    }
    println!("\n* built-in. plugins dir: {}", mgr.plugins_dir.display());
    0
}

fn cmd_info(mgr: &PluginManager, name: &str) -> i32 {
    match mgr.find(name) {
        Some(p) => {
            println!("name:        {}", p.manifest.name);
            println!("version:     {}", p.manifest.version);
            println!("type:        {}{}", p.manifest.kind, if p.builtin { " (built-in)" } else { "" });
            println!("status:      {}", if p.disabled { "disabled" } else { "enabled" });
            if !p.manifest.description.is_empty() {
                println!("description: {}", p.manifest.description);
            }
            if !p.manifest.author.is_empty() {
                println!("author:      {}", p.manifest.author);
            }
            if let Some(dir) = &p.dir {
                println!("dir:         {}", dir.display());
            }
            if !p.manifest.tools.is_empty() {
                println!("tools:");
                for t in &p.manifest.tools {
                    println!("  - {}.{}: {}", p.manifest.name, t.name, t.description);
                }
            }
            0
        }
        None => {
            eprintln!("error: plugin '{}' not found", name);
            1
        }
    }
}

fn cmd_run(mgr: &PluginManager, rest: &[String]) -> i32 {
    if rest.is_empty() {
        eprintln!("usage: termuxai plugin run <plugin>.<tool> [input...]");
        return 2;
    }
    let spec = &rest[0];
    let (plugin, tool) = match spec.split_once('.') {
        Some((p, t)) => (p, t),
        None => {
            eprintln!("error: tool must be written as <plugin>.<tool>");
            return 2;
        }
    };
    let input = rest[1..].join(" ");
    match mgr.run_tool(plugin, tool, &input) {
        Ok(out) => {
            print!("{}", out.output);
            if !out.output.ends_with('\n') {
                println!();
            }
            if out.success {
                0
            } else {
                1
            }
        }
        Err(e) => {
            eprintln!("error: {}", e);
            1
        }
    }
}

fn cmd_market(mgr: &PluginManager, rest: &[String]) -> i32 {
    let mut refresh = false;
    let mut keyword = String::new();
    for arg in rest {
        if arg == "--refresh" || arg == "-r" || arg == "update" {
            refresh = true;
        } else if keyword.is_empty() {
            keyword = arg.clone();
        }
    }
    if let Err(e) = mgr.market(refresh) {
        eprintln!("error: {}", e);
        return 1;
    }
    match mgr.search_market(&keyword) {
        Ok(entries) => {
            println!("{:<16} {:<12} {:<10} {}", "NAME", "VERSION", "TYPE", "DESCRIPTION");
            for e in entries {
                let desc = if e.kind == "dsh" {
                    format!("{} (dsh: {})", e.description, e.package.clone().unwrap_or_default())
                } else {
                    e.description.clone()
                };
                println!("{:<16} {:<12} {:<10} {}", e.name, e.version, e.kind, desc);
            }
            0
        }
        Err(e) => {
            eprintln!("error: {}", e);
            1
        }
    }
}

fn cmd_dsh(mgr: &PluginManager, rest: &[String], profile: &str) -> i32 {
    let sub = rest.first().map(|s| s.as_str()).unwrap_or("status");
    match sub {
        "status" => {
            println!("profile: {}", profile);
            match mgr.dsh_version() {
                Ok(v) => {
                    println!("dsh:     {}", v);
                    0
                }
                Err(e) => {
                    eprintln!("dsh:     not available ({})", e);
                    1
                }
            }
        }
        "list" | "ls" => match mgr.dsh_list(profile) {
            Ok(out) => {
                print!("{}", out.output);
                if !out.output.ends_with('\n') {
                    println!();
                }
                if out.success { 0 } else { 1 }
            }
            Err(e) => {
                eprintln!("error: {}", e);
                1
            }
        },
        "add" | "install" => match rest.get(1) {
            Some(pkg) => match mgr.dsh_add(profile, pkg) {
                Ok(msg) => {
                    println!("{}", msg);
                    0
                }
                Err(e) => {
                    eprintln!("error: {}", e);
                    1
                }
            },
            None => {
                eprintln!("usage: termuxai plugin dsh add <npm-package> [--profile P]");
                2
            }
        },
        "remove" | "rm" => match rest.get(1) {
            Some(pkg) => match mgr.dsh_remove(profile, pkg) {
                Ok(out) => {
                    print!("{}", out.output);
                    if out.success { 0 } else { 1 }
                }
                Err(e) => {
                    eprintln!("error: {}", e);
                    1
                }
            },
            None => {
                eprintln!("usage: termuxai plugin dsh remove <npm-package>");
                2
            }
        },
        "run" => {
            let prompt = rest[1..].join(" ");
            if prompt.trim().is_empty() {
                eprintln!("usage: termuxai plugin dsh run <prompt> [--profile P]");
                return 2;
            }
            match mgr.dsh_run(profile, &prompt, None) {
                Ok(out) => {
                    print!("{}", out.output);
                    if !out.output.ends_with('\n') {
                        println!();
                    }
                    if out.success { 0 } else { 1 }
                }
                Err(e) => {
                    eprintln!("error: {}", e);
                    1
                }
            }
        }
        other => {
            eprintln!("error: unknown dsh command '{}'", other);
            2
        }
    }
}

// ---------- helpers ----------

fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name == "." || name == ".." {
        return Err("invalid plugin name".to_string());
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return Err(format!(
            "invalid plugin name '{}': use letters, digits, '-', '_' or '.'",
            name
        ));
    }
    Ok(())
}

fn safe_relative(rel: &str) -> bool {
    let p = Path::new(rel);
    !p.is_absolute()
        && p.components()
            .all(|c| matches!(c, std::path::Component::Normal(_) | std::path::Component::CurDir))
}

fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .or_else(|| env::var_os("USERPROFILE").filter(|v| !v.is_empty()))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(unix)]
fn shell_command(command: &str) -> Command {
    let mut c = Command::new("bash");
    c.arg("-c").arg(command);
    c
}

#[cfg(windows)]
fn shell_command(command: &str) -> Command {
    let mut c = Command::new("cmd");
    c.arg("/C").arg(command);
    c
}

fn command_available(prog: &str, args: &[&str]) -> bool {
    Command::new(prog)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

struct ProcOutput {
    code: i32,
    output: String,
}

fn run_process(mut cmd: Command, stdin_data: Option<&str>, timeout: Duration) -> Result<ProcOutput, String> {
    cmd.stdin(if stdin_data.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    });
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("failed to start process: {}", e))?;
    let stdin = child.stdin.take();
    if let (Some(mut stdin), Some(data)) = (stdin, stdin_data) {
        let bytes = data.as_bytes().to_vec();
        thread::spawn(move || {
            let _ = stdin.write_all(&bytes);
            let _ = stdin.flush();
        });
    }
    let mut stdout = child.stdout.take().ok_or("no stdout pipe")?;
    let mut stderr = child.stderr.take().ok_or("no stderr pipe")?;
    let out_thread = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout.read_to_end(&mut buf);
        buf
    });
    let err_thread = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stderr.read_to_end(&mut buf);
        buf
    });
    let start = Instant::now();
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break Some(st),
            Ok(None) => {
                if start.elapsed() > timeout {
                    timed_out = true;
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
                thread::sleep(Duration::from_millis(30));
            }
            Err(e) => {
                let _ = child.kill();
                return Err(format!("wait failed: {}", e));
            }
        }
    };
    let out_bytes = out_thread.join().unwrap_or_default();
    let err_bytes = err_thread.join().unwrap_or_default();
    let mut text = String::from_utf8_lossy(&out_bytes).into_owned();
    let err = String::from_utf8_lossy(&err_bytes);
    if !err.is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&err);
    }
    if timed_out {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&format!("[timeout after {}s]\n", timeout.as_secs()));
    }
    let code = status.and_then(|s| s.code()).unwrap_or(if timed_out { 124 } else { -1 });
    Ok(ProcOutput { code, output: text })
}

fn fetch_text(url: &str, timeout_secs: u64) -> Result<String, String> {
    let bytes = fetch_bytes(url, timeout_secs)?;
    String::from_utf8(bytes).map_err(|e| format!("response is not UTF-8: {}", e))
}

fn fetch_bytes(url: &str, timeout_secs: u64) -> Result<Vec<u8>, String> {
    if let Some(path) = url.strip_prefix("file://") {
        return fs::read(path).map_err(|e| format!("read {}: {}", path, e));
    }
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return fs::read(url).map_err(|e| format!("read {}: {}", url, e));
    }
    if url.starts_with("http://") {
        let resp = http::get(url, Duration::from_secs(timeout_secs))?;
        if resp.status >= 200 && resp.status < 300 {
            return Ok(resp.body);
        }
        // fall through to curl for redirects / unusual servers
    }
    // HTTPS (and fallback): use curl, available on Termux, Linux, macOS and Windows 10+.
    let tmp = env::temp_dir().join(format!("taih-fetch-{}-{}.tmp", std::process::id(), now_nanos()));
    let status = Command::new("curl")
        .args(["-fsSL", "--max-time", &timeout_secs.to_string(), "-o"])
        .arg(&tmp)
        .arg(url)
        .status();
    match status {
        Ok(s) if s.success() => {
            let data = fs::read(&tmp).map_err(|e| e.to_string());
            let _ = fs::remove_file(&tmp);
            data
        }
        Ok(s) => {
            let _ = fs::remove_file(&tmp);
            Err(format!("curl exited with {}", s))
        }
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            Err(format!("curl not available for HTTPS fetch: {}", e))
        }
    }
}

fn now_nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

fn looks_like_json(bytes: &[u8]) -> bool {
    bytes
        .iter()
        .find(|b| !b.is_ascii_whitespace())
        .map(|b| *b == b'{')
        .unwrap_or(false)
}

fn copy_dir(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name();
        if name == ".git" || name == "target" || name == "node_modules" {
            continue;
        }
        let from = entry.path();
        let to = dst.join(&name);
        if from.is_dir() {
            copy_dir(&from, &to)?;
        } else {
            fs::copy(&from, &to).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn builtin_market() -> MarketIndex {
    MarketIndex {
        name: "Termux AI Harness Plugin Market".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        updated: "2026-12-26".to_string(),
        plugins: vec![
            MarketEntry {
                name: "dsh".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
                description: "DeepSeek Harness 桥接：调用 dsh profile 里安装的所有 DSH / Cordis 插件".to_string(),
                kind: "dsh".to_string(),
                url: None,
                package: Some("@deepseek-ai/dsh".to_string()),
                author: "Huangqia123".to_string(),
                tags: vec!["builtin".to_string(), "dsh".to_string(), "core".to_string()],
                builtin: true,
            },
            MarketEntry {
                name: "hello".to_string(),
                version: "1.0.0".to_string(),
                description: "官方示例原生插件：返回问候并展示插件环境变量".to_string(),
                kind: "native".to_string(),
                url: Some("https://huangqia123.github.io/termux-ai-harness/plugins/packages/hello-1.0.0.tar.gz".to_string()),
                package: None,
                author: "Huangqia123".to_string(),
                tags: vec!["official".to_string(), "example".to_string()],
                builtin: false,
            },
            MarketEntry {
                name: "dshmarket".to_string(),
                version: "1.88.11".to_string(),
                description: "DeepSeek Harness 可视化插件市场：在 DSH 内浏览、搜索并一键安装社区插件".to_string(),
                kind: "dsh".to_string(),
                url: None,
                package: Some("dshmarket".to_string()),
                author: "dshmarket".to_string(),
                tags: vec!["dsh".to_string(), "marketplace".to_string(), "ui".to_string()],
                builtin: false,
            },
            MarketEntry {
                name: "dsh-mole".to_string(),
                version: "0.1.12".to_string(),
                description: "DeepSeek Harness 的 Mole 清理技能：用 AI 清理磁盘垃圾与残留（macOS / Windows）".to_string(),
                kind: "dsh".to_string(),
                url: None,
                package: Some("dsh-mole".to_string()),
                author: "tw93".to_string(),
                tags: vec!["dsh".to_string(), "cleanup".to_string(), "skill".to_string()],
                builtin: false,
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_home(tag: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("taih-plugins-test-{}-{}", tag, now_nanos()));
        let _ = fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn plugin_name_validation() {
        assert!(validate_name("hello").is_ok());
        assert!(validate_name("../evil").is_err());
        assert!(validate_name("a/b").is_err());
        assert!(validate_name("").is_err());
    }

    #[test]
    fn parses_dsh_input_plain_and_json() {
        let (p, prof, mode) = parse_dsh_input("hello world");
        assert_eq!(p, "hello world");
        assert!(prof.is_none() && mode.is_none());
        let (p, prof, mode) =
            parse_dsh_input(r#"{"prompt":"do it","profile":"web","permission_mode":"workspace-write"}"#);
        assert_eq!(p, "do it");
        assert_eq!(prof.as_deref(), Some("web"));
        assert_eq!(mode.as_deref(), Some("workspace-write"));
    }

    #[test]
    fn installs_and_runs_native_plugin() {
        let home = temp_home("native");
        env::set_var("TAIH_HOME", &home);
        let mgr = PluginManager::new();
        mgr.ensure_dirs();
        let src = home.join("src_plugin");
        fs::create_dir_all(&src).unwrap();
        fs::write(
            src.join("plugin.json"),
            r#"{"name":"hello-test","version":"1.0.0","type":"native","description":"t","tools":[{"name":"greet","description":"g","command":"printf 'hi %s %s' \"$TAIH_INPUT\" \"$TAIH_PLUGIN\"","confirm":false}]}"#,
        )
        .unwrap();
        mgr.install_local_dir(&src).unwrap();
        let all = mgr.all();
        let p = all.iter().find(|p| p.manifest.name == "hello-test").unwrap();
        assert!(!p.disabled);
        let out = mgr.run_tool("hello-test", "greet", "Bob").unwrap();
        assert!(out.success, "output: {}", out.output);
        assert_eq!(out.output, "hi Bob hello-test");
        assert!(mgr.agent_prompt_addon().contains("hello-test.greet"));
        fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn market_search_filters() {
        let home = temp_home("market");
        env::set_var("TAIH_HOME", &home);
        let mgr = PluginManager::new();
        mgr.ensure_dirs();
        let all = mgr.search_market("").unwrap();
        assert!(all.iter().any(|e| e.name == "dsh"));
        let hit = mgr.search_market("market").unwrap();
        assert!(hit.iter().any(|e| e.name == "dshmarket"));
    }

    #[test]
    fn disabled_plugin_is_hidden_from_tools() {
        let home = temp_home("disable");
        env::set_var("TAIH_HOME", &home);
        let mgr = PluginManager::new();
        mgr.ensure_dirs();
        fs::create_dir_all(mgr.plugins_dir.join("p1")).unwrap();
        fs::write(
            mgr.plugins_dir.join("p1/plugin.json"),
            r#"{"name":"p1","version":"1.0.0","tools":[{"name":"t","command":"echo hi"}]}"#,
        )
        .unwrap();
        mgr.disable("p1").unwrap();
        assert!(mgr.find_tool("p1", "t").is_none());
        mgr.enable("p1").unwrap();
        assert!(mgr.find_tool("p1", "t").is_some());
        fs::remove_dir_all(&home).unwrap();
    }
}