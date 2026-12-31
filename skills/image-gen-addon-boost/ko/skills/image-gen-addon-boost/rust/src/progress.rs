//! 스텝과 내려받기의 진행 표시.
//!
//! 터미널에서는 같은 줄을 고쳐 쓴다. 파이프나 파일에는 스텝마다, 내려받기는 10%마다 한 줄을 남겨
//! 명령을 대신 실행한 프로그램이 기록에서 진행 상황을 읽을 수 있게 한다.

use std::io::IsTerminal;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::store::human_size;

/// 파이프나 파일에 내려받기 진행을 남기는 간격(%)
const LOG_PERCENT_STEP: u64 = 10;
/// 마지막으로 기록한 내려받기 구간. 파일마다 0부터 다시 센다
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
            Progress::Step { current, total } => format!("  스텝 {current}/{total}"),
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

    /// 기록에 남길 줄. 같은 구간 안의 내려받기 진행은 남기지 않는다
    fn log_line(self) -> Option<String> {
        match self {
            Progress::Step { current, total } => Some(format!("스텝 {current}/{total}")),
            Progress::Download {
                received,
                total,
                speed,
            } => {
                let section = received * 100 / total.max(1) / LOG_PERCENT_STEP;
                (LOGGED_SECTION.swap(section, Ordering::Relaxed) != section).then(|| {
                    format!(
                        "내려받기 {}%  {}/s",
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
            Some("스텝 2/4")
        );
    }
}
