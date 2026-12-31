//! Progress display for steps and downloads.
//!
//! A terminal rewrites the same line. A pipe or a file gets one line for each step and for each 10% of a download,
//! so that a program that ran the command can read the progress from the log.

use std::io::IsTerminal;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::store::human_size;

/// Interval (%) at which download progress is written to a pipe or a file
const LOG_PERCENT_STEP: u64 = 10;
/// The download section logged last. Counts from 0 again for each file
static LOGGED_SECTION: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    Step {
        current: u64,
        total: u64,
    },
    Download {
        received: u64,
        total: u64,
        speed: u64,
    },
    Finished,
}

pub fn show(progress: Progress) {
    if std::io::stderr().is_terminal() {
        eprint!("\r{:30}\r", progress.terminal_text());
    } else if let Some(line) = progress.log_line() {
        eprintln!("{line}");
    }
}

impl Progress {
    fn terminal_text(self) -> String {
        match self {
            Progress::Step { current, total } => format!("  step {current}/{total}"),
            Progress::Download {
                received,
                total,
                speed,
            } => {
                let percent = received as f64 / total as f64 * 100.0;
                format!("  {percent:5.1}%  {}/s", human_size(speed))
            }
            Progress::Finished => String::new(),
        }
    }

    /// The line to leave in the log. Download progress within the same section is not logged
    fn log_line(self) -> Option<String> {
        match self {
            Progress::Step { current, total } => Some(format!("step {current}/{total}")),
            Progress::Download {
                received,
                total,
                speed,
            } => {
                let section = received * 100 / total.max(1) / LOG_PERCENT_STEP;
                (LOGGED_SECTION.swap(section, Ordering::Relaxed) != section).then(|| {
                    format!(
                        "download {}%  {}/s",
                        section * LOG_PERCENT_STEP,
                        human_size(speed)
                    )
                })
            }
            Progress::Finished => {
                LOGGED_SECTION.store(0, Ordering::Relaxed);
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_is_logged_once_per_section() {
        let at = |received| Progress::Download {
            received,
            total: 1000,
            speed: 5,
        };
        Progress::Finished.log_line();
        assert!(at(50).log_line().is_none());
        assert!(at(120).log_line().is_some());
        assert!(at(180).log_line().is_none());
        assert!(at(200).log_line().is_some());
        assert_eq!(
            Progress::Step {
                current: 2,
                total: 4
            }
            .log_line()
            .as_deref(),
            Some("step 2/4")
        );
    }
}
