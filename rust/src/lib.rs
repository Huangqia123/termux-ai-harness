//! Termux AI Harness Rust core.
//!
//! v2.1.5 adds the plugin engine ("everything is a plugin"): native plugins,
//! a DeepSeek Harness (dsh) bridge and the plugin marketplace.
//!
//! v2.1.0 rewrote the shell-facing tools from Bash/Python into Rust:
//! - `termuxai`         local llama.cpp chat client
//! - `termuxai-harness` human-in-the-loop shell agent
//! - `taih-gateway`     token-protected cloud gateway with SSE streaming

pub mod agent;
pub mod chat;
pub mod client;
pub mod config;
pub mod gateway;
pub mod http;
pub mod plugins;
pub mod protocol;

/// Print a short version banner shared by all binaries.
pub fn version_string(binary: &str) -> String {
    format!("{} {}", binary, env!("CARGO_PKG_VERSION"))
}