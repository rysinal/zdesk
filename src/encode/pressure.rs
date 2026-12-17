//! Per-process queue counters for single-session relays.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

#[derive(Default)]
pub(crate) struct Wait {
    count: AtomicU64,
    total: AtomicU64,
    peak: AtomicU64,
}

impl Wait {
    const fn new() -> Self {
        Self {
            count: AtomicU64::new(0),
            total: AtomicU64::new(0),
            peak: AtomicU64::new(0),
        }
    }

    pub(crate) fn record(&self, us: u64) {
        self.count.fetch_add(1, Relaxed);
        self.total.fetch_add(us, Relaxed);
        self.peak.fetch_max(us, Relaxed);
    }

    fn drain(&self) -> [u64; 3] {
        [
            self.count.swap(0, Relaxed),
            self.total.swap(0, Relaxed),
            self.peak.swap(0, Relaxed),
        ]
    }
}

pub(crate) static BYTES: Wait = Wait::new();
pub(crate) static COUNT: Wait = Wait::new();
pub(crate) static LAG: Wait = Wait::new();
static LOW: AtomicU64 = AtomicU64::new(u64::MAX);
static HIGH: AtomicU64 = AtomicU64::new(0);
static FLIGHT: AtomicU64 = AtomicU64::new(0);

pub(crate) fn budget(limit: u64, ahead: u64) {
    LOW.fetch_min(limit, Relaxed);
    HIGH.fetch_max(limit, Relaxed);
    FLIGHT.fetch_max(ahead, Relaxed);
}

#[cfg(unix)]
static RECEIVER: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

#[cfg(unix)]
pub(crate) fn via_gateway() -> bool {
    RECEIVER.get().is_some()
}

#[cfg(unix)]
/// Register the diagnostic socket of a local relay. Its pong only acknowledges the local hop.
pub fn init(path: std::path::PathBuf) {
    let _ = RECEIVER.set(path);
}

// 仅向实例私有目录内临时绑定的诊断端发送。无监听、缓冲区满或退出均不等待、不重试。
#[cfg(unix)]
pub(crate) fn report() {
    let low = LOW.swap(u64::MAX, Relaxed);
    let high = HIGH.swap(0, Relaxed);
    let flight = FLIGHT.swap(0, Relaxed);
    let sample = [
        BYTES.drain(),
        COUNT.drain(),
        LAG.drain(),
        [low.min(high), high, flight],
    ];
    let Some(path) = RECEIVER.get().filter(|p| p.exists()) else {
        return;
    };
    if let Ok(socket) = std::os::unix::net::UnixDatagram::unbound()
        && socket.set_nonblocking(true).is_ok()
        && let Ok(data) = serde_json::to_vec(&sample)
    {
        let _ = socket.send_to(&data, path);
    }
}

#[test]
fn wait_counters_report_only_the_last_interval() {
    let wait = Wait::new();
    wait.record(3000);
    wait.record(1200);
    assert_eq!(wait.drain(), [2, 4200, 3000]);
    assert_eq!(wait.drain(), [0; 3]);
}
