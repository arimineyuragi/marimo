use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use marimo_core::system::{self, DiskBytes};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::hit::HitState;
use crate::scale::PanelDisplay;

const SYSTEM_USAGE_EVENT: &str = "system-usage";

const SAMPLE_INTERVAL: Duration = Duration::from_secs(2);
/// CPU の使用率とディスクの速さは二度の読み取りの差で決まるので、測り始めだけは短い間隔で二度目を読み、最初の値を早く出す。
const FIRST_INTERVAL: Duration = Duration::from_millis(500);
const IDLE_INTERVAL: Duration = Duration::from_millis(500);

/// フロントエンドの systemUsage.ts の SystemUsage と同じ形。
#[derive(Debug, Clone, Copy, Serialize)]
struct SystemUsage {
    /// 全コアを合わせて 100 とする使用率（%）。
    cpu: f64,
    memory_used: u64,
    memory_total: u64,
    memory_high: bool,
    disk: Option<DiskRate>,
}

/// 1 秒あたりのバイト数。
#[derive(Debug, Clone, Copy, Serialize)]
struct DiskRate {
    read: f64,
    written: f64,
}

/// ディスクを外した直後は累計が減るので、減った分は 0 とする。
fn disk_rate(a: DiskBytes, b: DiskBytes, elapsed: Duration) -> DiskRate {
    let rate = |a: u64, b: u64| b.saturating_sub(a) as f64 / elapsed.as_secs_f64();
    DiskRate {
        read: rate(a.read, b.read),
        written: rate(a.written, b.written),
    }
}

/// 設定で負荷の表示がオンか。オフの間は測らない。
#[derive(Debug, Default)]
pub struct SystemUsageState {
    enabled: AtomicBool,
}

impl SystemUsageState {
    /// パネルを隠している間も設定がオンなら測り続け、戻したときにグラフが途切れないようにする。
    pub fn set(&self, display: PanelDisplay) {
        self.enabled
            .store(display.show_system_usage, Ordering::Relaxed);
    }

    fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }
}

pub fn spawn(app: AppHandle, state: Arc<SystemUsageState>, hits: Arc<HitState>) {
    thread::spawn(move || {
        let mut previous: Option<(system::CpuTimes, Option<DiskBytes>, Instant)> = None;
        loop {
            if !state.is_enabled() || hits.is_hidden() {
                previous = None;
                thread::sleep(IDLE_INTERVAL);
                continue;
            }
            let next = system::cpu_times().map(|cpu| (cpu, system::disk_bytes(), Instant::now()));
            let interval = if previous.is_some() {
                SAMPLE_INTERVAL
            } else {
                FIRST_INTERVAL
            };
            if let (Some((cpu_a, disk_a, at_a)), Some((cpu_b, disk_b, at_b))) = (&previous, &next)
                && let Some(cpu) = system::cpu_percent(cpu_a, cpu_b)
                && let Some(memory) = system::memory()
            {
                let usage = SystemUsage {
                    cpu,
                    memory_used: memory.used,
                    memory_total: memory.total,
                    memory_high: memory.high,
                    disk: disk_a
                        .zip(*disk_b)
                        .map(|(a, b)| disk_rate(a, b, *at_b - *at_a)),
                };
                if let Err(e) = app.emit(SYSTEM_USAGE_EVENT, usage) {
                    eprintln!("marimo: cannot emit system usage: {e}");
                }
            }
            previous = next;
            thread::sleep(interval);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scale::PanelStyle;

    #[test]
    fn keeps_measuring_while_panel_is_collapsed() {
        let state = SystemUsageState::default();
        state.set(PanelDisplay {
            show_system_usage: true,
            panel_style: PanelStyle::Detail,
            ..PanelDisplay::default()
        });
        assert!(state.is_enabled());

        state.set(PanelDisplay {
            show_system_usage: true,
            panel_style: PanelStyle::Collapsed,
            ..PanelDisplay::default()
        });
        assert!(state.is_enabled());

        state.set(PanelDisplay {
            show_system_usage: false,
            panel_style: PanelStyle::Detail,
            ..PanelDisplay::default()
        });
        assert!(!state.is_enabled());

        state.set(PanelDisplay {
            show_system_usage: false,
            panel_style: PanelStyle::Collapsed,
            ..PanelDisplay::default()
        });
        assert!(!state.is_enabled());
    }
}
