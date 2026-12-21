use log::{LevelFilter, Log, Metadata, Record, SetLoggerError};

const MAXIMUM_LEVEL: LevelFilter = LevelFilter::Warn;

static CONSOLE_LOGGER: ConsoleLogger = ConsoleLogger;

struct ConsoleLogger;

impl Log for ConsoleLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= MAXIMUM_LEVEL
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            eprintln!("[{} {}] {}", record.level(), record.target(), record.args());
        }
    }

    fn flush(&self) {}
}

pub fn install() -> Result<(), SetLoggerError> {
    log::set_logger(&CONSOLE_LOGGER)?;
    log::set_max_level(MAXIMUM_LEVEL);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use log::Level;

    fn compute_enabled(level: Level) -> bool {
        CONSOLE_LOGGER.enabled(&Metadata::builder().level(level).build())
    }

    #[test]
    fn test_enabled_accepts_error() {
        assert!(compute_enabled(Level::Error));
    }

    #[test]
    fn test_enabled_accepts_warn() {
        assert!(compute_enabled(Level::Warn));
    }

    #[test]
    fn test_enabled_rejects_info() {
        assert!(!compute_enabled(Level::Info));
    }

    #[test]
    fn test_enabled_rejects_trace() {
        assert!(!compute_enabled(Level::Trace));
    }
}
