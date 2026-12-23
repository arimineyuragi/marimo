use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use marimo_core::system;
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::hit::HitState;
use crate::scale::{PanelDisplay, PanelStyle};

const SYSTEM_USAGE_EVENT: &str = "system-usage";

const SAMPLE_INTERVAL: Duration = Duration::from_secs(2);
/// CPU の使用率は二度の読み取りの差で決まるので、測り始めだけは短い間隔で二度目を読み、最初の値を早く出す。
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
}

/// 欄を出しているか。出していない間は測らない。
#[derive(Debug, Default)]
pub struct SystemUsageState {
    shown: AtomicBool,
}

impl SystemUsageState {
    /// パネルを隠している間は、設定がオンでも欄を出さない。
    pub fn set(&self, display: PanelDisplay) {
        self.shown.store(
            display.show_system_usage && display.panel_style == PanelStyle::Detail,
            Ordering::Relaxed,
        );
    }
}

pub fn spawn(app: AppHandle, state: Arc<SystemUsageState>, hits: Arc<HitState>) {
    thread::spawn(move || {
        let mut previous = None;
        loop {
            if !state.shown.load(Ordering::Relaxed) || hits.is_hidden() {
                previous = None;
                thread::sleep(IDLE_INTERVAL);
                continue;
            }
            let next = system::cpu_times();
            let interval = if previous.is_some() {
                SAMPLE_INTERVAL
            } else {
                FIRST_INTERVAL
            };
            if let (Some(a), Some(b)) = (&previous, &next)
                && let Some(cpu) = system::cpu_percent(a, b)
                && let Some(memory) = system::memory()
            {
                let usage = SystemUsage {
                    cpu,
                    memory_used: memory.used,
                    memory_total: memory.total,
                    memory_high: memory.high,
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
