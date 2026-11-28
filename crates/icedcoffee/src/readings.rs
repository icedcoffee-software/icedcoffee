//! Periodic sensor reads from proc and sysfs.

use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use icedcoffee_core::{
    CpuTimes, NetDev, Readings, cpu_percent, net_rate, parse_battery, parse_cpu, parse_meminfo,
    parse_netdev,
};

/// Mutable state for delta calculations.
pub struct SensorState {
    last_cpu: Option<CpuTimes>,
    last_net: Vec<NetDev>,
    last_sample_ms: u64,
}

impl SensorState {
    /// Creates empty sensor state.
    pub fn new() -> Self {
        Self {
            last_cpu: None,
            last_net: Vec::new(),
            last_sample_ms: 0,
        }
    }

    /// Samples system values into readings.
    pub fn sample(&mut self, offset_min: i32) -> Readings {
        let now_unix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let elapsed = now_ms.saturating_sub(self.last_sample_ms);
        self.last_sample_ms = now_ms;

        let cpu = read_cpu(&mut self.last_cpu);
        let mem = read_mem();
        let bat = read_battery();
        let net = read_net(&mut self.last_net, elapsed);

        Readings {
            now_unix,
            offset_min,
            cpu,
            mem,
            bat,
            net,
            title: String::new(),
            workspaces: Vec::new(),
            commands: Default::default(),
            notification_count: 0,
        }
    }
}

impl Default for SensorState {
    fn default() -> Self {
        Self::new()
    }
}

fn read_cpu(last: &mut Option<CpuTimes>) -> Option<f64> {
    let line = fs::read_to_string("/proc/stat").ok()?;
    let first = line.lines().next()?;
    let next = parse_cpu(first)?;
    let out = match last.as_ref() {
        Some(prev) => cpu_percent(prev, &next),
        None => None,
    };
    *last = Some(next);
    out
}

fn read_mem() -> Option<icedcoffee_core::Memory> {
    let text = fs::read_to_string("/proc/meminfo").ok()?;
    parse_meminfo(&text)
}

fn read_battery() -> Option<icedcoffee_core::Battery> {
    let root = fs::read_dir("/sys/class/power_supply").ok()?;
    for entry in root.flatten() {
        let path = entry.path();
        let cap_path = path.join("capacity");
        let status_path = path.join("status");
        let Ok(cap) = fs::read_to_string(&cap_path) else {
            continue;
        };
        let Ok(status) = fs::read_to_string(&status_path) else {
            continue;
        };
        if let Some(bat) = parse_battery(cap.trim(), status.trim()) {
            return Some(bat);
        }
    }
    None
}

fn read_net(last: &mut Vec<NetDev>, elapsed_ms: u64) -> Option<icedcoffee_core::NetRate> {
    if elapsed_ms == 0 {
        return None;
    }
    let text = fs::read_to_string("/proc/net/dev").ok()?;
    let next = parse_netdev(&text);
    let out = net_rate(last, &next, elapsed_ms);
    *last = next;
    out
}

/// Local timezone offset in minutes east of UTC.
pub fn local_offset_min() -> i32 {
    let mut t: libc::time_t = 0;
    let _ = unsafe { libc::time(&mut t) };
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { libc::localtime_r(&t, &mut tm) }.is_null() {
        return 0;
    }
    #[cfg(target_env = "gnu")]
    {
        (tm.tm_gmtoff / 60) as i32
    }
    #[cfg(not(target_env = "gnu"))]
    {
        let _ = tm;
        0
    }
}
