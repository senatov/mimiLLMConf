//! Shared constants for ports, limits, and timeouts.

// Server ports
pub const PORT_FAST: u16 = 18081;
pub const PORT_DEEP: u16 = 18082;
pub const PORT_PREVIEW: u16 = 18083;

// Context window limits (in tokens)
pub const DEFAULT_CONTEXT: u32 = 8192;
pub const MIN_CONTEXT: u32 = 512;
pub const MAX_CONTEXT: u32 = 131_072;

// Logging
pub const LOG_SIZE_LIMIT: u64 = 8 * 1024 * 1024; // 8 MiB
pub const LOG_SESSIONS_TO_KEEP: usize = 10;
pub const LOG_BACKUPS_TO_KEEP: usize = 3;

// Monitoring
pub const MONITOR_POLL_INTERVAL_SECS: u64 = 5;
pub const HTTP_TIMEOUT_MS: u64 = 900;
pub const HTTP_BODY_LIMIT: u64 = 512 * 1024;

// Project check
pub const CHECK_DISPLAY_BYTES: u64 = 64 * 1024;
pub const CHECK_ANALYSIS_BYTES: usize = 12 * 1024;

// Paths
pub const APP_DATA_DIR: &str = ".mimi/mimiLLMConf";
pub const LOCAL_QWEN_DIR: &str = ".local/share/local-qwen";
pub const LOCAL_QWEN_BIN: &str = ".local/bin/local-qwen";
pub const PROFILE_FILE: &str = "profile.plist";
pub const CHECK_SCRIPT: &str = "Script/check.sh";
