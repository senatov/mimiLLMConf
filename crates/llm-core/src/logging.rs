//! Shared process logger for GPUI and the portable CLI.
use flexi_logger::{
    Cleanup, Criterion, DeferredNow, Duplicate, FileSpec, Logger, LoggerHandle, Naming,
    filter::{LogLineFilter, LogLineWriter},
};
use log::{Level, Record};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::OnceLock,
};

use crate::constants;

static LOGGER: OnceLock<(Option<LoggerHandle>, Option<File>)> = OnceLock::new();

fn line(out: &mut dyn Write, now: &mut DeferredNow, r: &Record, console: bool) -> io::Result<()> {
    let (icon, level) = match r.level() {
        Level::Trace => ("🔍 ", "VERBOSE"),
        Level::Debug => ("🐞 ", "DEBUG"),
        Level::Info => ("ℹ️ ", "INFO"),
        Level::Warn => ("⚠️ ", "WARNING"),
        Level::Error => ("❗ ", "ERROR"),
    };
    let time = if console { "%H:%M:%S" } else { "%H:%M:%S%.3f" };
    write!(
        out,
        "{} {}{} {}:{} - {}",
        now.format(time),
        if console { icon } else { "" },
        level,
        r.target(),
        r.line().unwrap_or_default(),
        r.args()
    )
}

fn directory() -> Option<PathBuf> {
    crate::storage::root().map(|root| root.join("Logs"))
}

fn archive(dir: &Path, name: &str, current: &Path) -> io::Result<()> {
    let prefix = format!("{name}.previous-");
    if current.try_exists()? {
        let stamp = DeferredNow::new().format("%Y%m%d-%H%M%S-%f").to_string();
        fs::rename(current, dir.join(format!("{prefix}{stamp}.log")))?;
    }
    let mut sessions = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let file = entry.file_name();
        if let Some(id) = file
            .to_str()
            .and_then(|s| s.strip_prefix(&prefix))
            .and_then(|s| s.strip_suffix(".log"))
            && (19..=25).contains(&id.len())
            && id.bytes().all(|c| c.is_ascii_digit() || c == b'-')
            && entry.file_type()?.is_file()
        {
            sessions.push(entry.path());
        }
    }
    sessions.sort();
    for old in sessions
        .iter()
        .rev()
        .skip(constants::LOG_SESSIONS_TO_KEEP)
    {
        fs::remove_file(old)?;
    }
    Ok(())
}

struct FontProbeFilter;

impl LogLineFilter for FontProbeFilter {
    fn write(
        &self,
        now: &mut DeferredNow,
        record: &Record,
        output: &dyn LogLineWriter,
    ) -> io::Result<()> {
        // GPUI Kit intentionally resolves this nonexistent family to find the fallback.
        if record.level() == Level::Warn
            && record.target() == "gpui::text_system"
            && record.args().to_string().starts_with(
                "failed to load font Font { family: \"gpui-kit-font-that-is-not-installed\",",
            )
        {
            return Ok(());
        }
        output.write(now, record)
    }
}

fn console() -> Logger {
    // HTTP wire traces include local-qwen credentials, even when headers are redacted.
    Logger::try_with_str("warn,llm_app=trace,llm_core=trace,ureq=off,ureq_proto=off")
        .expect("static log level")
        .filter(Box::new(FontProbeFilter))
        .format_for_stderr(|w, t, r| line(w, t, r, true))
}

fn files(
    dir: &Path,
    name: &str,
    limit: u64,
) -> Result<(Logger, File), Box<dyn std::error::Error>> {
    fs::create_dir_all(dir)?;
    let lock = File::options()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(dir.join(format!("{name}.lock")))?;
    lock.try_lock()?;
    let spec = FileSpec::default()
        .directory(dir)
        .basename(name)
        .suppress_timestamp();
    let current = spec.as_pathbuf(Some("rCURRENT"));
    archive(dir, name, &current)?;
    #[cfg(unix)]
    {
        let alias = dir.join(format!("{name}.log"));
        if !alias.is_symlink() {
            std::os::unix::fs::symlink(&current, &alias)?;
        }
        #[cfg(all(target_os = "macos", not(test)))]
        {
            let tmp = Path::new("/tmp").join(format!("{name}.log"));
            if fs::read_link(&tmp).ok().as_ref() != Some(&current)
                && let Err(e) = std::os::unix::fs::symlink(&current, &tmp)
            {
                eprintln!("Cannot create temporary log link: {e}");
            }
        }
    }
    let logger = console()
        .log_to_file(spec)
        .duplicate_to_stderr(Duplicate::All)
        .format_for_files(|w, t, r| line(w, t, r, false))
        .rotate(
            Criterion::Size(limit),
            Naming::Numbers,
            Cleanup::KeepLogAndCompressedFiles(1, constants::LOG_BACKUPS_TO_KEEP),
        )
        .cleanup_in_background_thread(false);
    Ok((logger, lock))
}

pub fn initialize() {
    LOGGER.get_or_init(|| {
        let result = directory()
            .ok_or_else(|| io::Error::other("missing user directory").into())
            .and_then(|dir| files(&dir, "mimiLLMConf", constants::LOG_SIZE_LIMIT))
            .and_then(|(logger, lock)| Ok((Some(logger.start()?), Some(lock))));
        result.unwrap_or_else(|e| {
            eprintln!("File logging unavailable: {e}");
            (console().start().ok(), None)
        })
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotates_and_preserves_sessions() {
        let dir = std::env::temp_dir().join(format!("mimi-logs-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let (builder, lock) = files(&dir, "test", 32).unwrap();
        assert!(files(&dir, "test", 32).is_err());
        let (logger, handle) = builder
            .duplicate_to_stderr(Duplicate::None)
            .build()
            .unwrap();
        for target in ["ureq_proto::util", "ureq::run"] {
            assert!(
                !logger.enabled(
                    &log::Metadata::builder()
                        .level(Level::Trace)
                        .target(target)
                        .build()
                )
            );
        }
        for _ in 0..12 {
            logger.log(
                &Record::builder()
                    .target(module_path!())
                    .level(Level::Info)
                    .args(format_args!("rotation test message"))
                    .build(),
            );
        }
        drop((logger, handle, lock));
        let paths = || {
            fs::read_dir(&dir)
                .unwrap()
                .map(|e| e.unwrap().path())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            paths()
                .iter()
                .filter(|p| p.extension().unwrap() == "gz")
                .count(),
            3
        );
        assert_eq!(
            paths()
                .iter()
                .filter(
                    |p| p.to_string_lossy().contains("test_r0") && p.extension().unwrap() == "log"
                )
                .count(),
            1
        );
        let current = dir.join("test_rCURRENT.log");
        for _ in 0..12 {
            archive(&dir, "test", &current).unwrap();
            fs::write(&current, "next session").unwrap();
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(
            paths()
                .iter()
                .filter(|p| p.to_string_lossy().contains("test.previous-"))
                .count(),
            10
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
