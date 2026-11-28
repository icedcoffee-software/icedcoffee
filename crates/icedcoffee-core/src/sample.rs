//! `/proc` sample parsing and bar labels.

/// Battery reading.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Battery {
    pub percent: u8,
    pub charging: bool,
    pub full: bool,
}

/// Parses sysfs capacity and status strings.
pub fn parse_battery(capacity: &str, status: &str) -> Option<Battery> {
    let cap = capacity.trim().parse::<u8>().ok().filter(|c| *c <= 100);
    let st = status.trim();
    let percent = cap?;
    match st {
        "Charging" => Some(Battery {
            percent,
            charging: true,
            full: false,
        }),
        "Full" => Some(Battery {
            percent,
            charging: false,
            full: true,
        }),
        "Discharging" | "Not charging" => Some(Battery {
            percent,
            charging: false,
            full: false,
        }),
        _ => Some(Battery {
            percent,
            charging: false,
            full: false,
        }),
    }
}

/// CPU jiffies from `/proc/stat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuTimes {
    pub user: u64,
    pub nice: u64,
    pub system: u64,
    pub idle: u64,
    pub iowait: u64,
}

impl CpuTimes {
    fn total(&self) -> u64 {
        self.user + self.nice + self.system + self.idle + self.iowait
    }

    fn busy(&self) -> u64 {
        self.user + self.nice + self.system
    }
}

/// Parses the aggregate `cpu` line from `/proc/stat`.
pub fn parse_cpu(line: &str) -> Option<CpuTimes> {
    let mut parts = line.split_whitespace();
    let tag = parts.next()?;
    if tag != "cpu" {
        return None;
    }
    let user: u64 = parts.next()?.parse().ok()?;
    let nice: u64 = parts.next()?.parse().ok()?;
    let system: u64 = parts.next()?.parse().ok()?;
    let idle: u64 = parts.next()?.parse().ok()?;
    let iowait = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    Some(CpuTimes {
        user,
        nice,
        system,
        idle,
        iowait,
    })
}

/// CPU usage percent between two samples.
pub fn cpu_percent(prev: &CpuTimes, next: &CpuTimes) -> Option<f64> {
    let total_delta = next.total().saturating_sub(prev.total());
    if total_delta == 0 {
        return None;
    }
    let busy_delta = next.busy().saturating_sub(prev.busy());
    let idle_delta = (next.idle + next.iowait).saturating_sub(prev.idle + prev.iowait);
    let busy = busy_delta.min(total_delta.saturating_sub(idle_delta));
    Some((f64::from(busy as u32) / f64::from(total_delta as u32)) * 100.0)
}

/// Memory totals from `/proc/meminfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Memory {
    pub total_kib: u64,
    pub available_kib: u64,
}

/// Reads `MemTotal` and `MemAvailable` from meminfo text.
pub fn parse_meminfo(text: &str) -> Option<Memory> {
    let mut total = None;
    let mut avail = None;
    for line in text.lines() {
        if line.starts_with("MemTotal:") {
            total = line.split_whitespace().nth(1)?.parse().ok();
        } else if line.starts_with("MemAvailable:") {
            avail = line.split_whitespace().nth(1)?.parse().ok();
        }
    }
    Some(Memory {
        total_kib: total?,
        available_kib: avail?,
    })
}

/// Used memory fraction in percent.
pub fn mem_percent(mem: &Memory) -> f64 {
    if mem.total_kib == 0 {
        return 0.0;
    }
    let used = mem.total_kib.saturating_sub(mem.available_kib);
    (f64::from(used as u32) / f64::from(mem.total_kib as u32)) * 100.0
}

/// One network interface counter row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetDev {
    pub name: String,
    pub rx: u64,
    pub tx: u64,
}

/// Parses `/proc/net/dev` rows, skipping loopback names.
pub fn parse_netdev(text: &str) -> Vec<NetDev> {
    let mut out = Vec::new();
    for line in text.lines().skip(2) {
        let Some((name, rest)) = line.split_once(':') else {
            continue;
        };
        let name = name.trim();
        if name == "lo" {
            continue;
        }
        let mut nums = rest.split_whitespace();
        let rx: u64 = nums.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let _skip = nums.nth(7);
        let tx: u64 = nums.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        out.push(NetDev {
            name: name.to_string(),
            rx,
            tx,
        });
    }
    out
}

/// Byte rates summed across interfaces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NetRate {
    pub rx_bps: f64,
    pub tx_bps: f64,
}

fn sum_rx_tx(devs: &[NetDev]) -> (u64, u64) {
    devs.iter().fold((0, 0), |(r, t), d| (r + d.rx, t + d.tx))
}

/// Computes throughput from two netdev snapshots.
pub fn net_rate(prev: &[NetDev], next: &[NetDev], elapsed_ms: u64) -> Option<NetRate> {
    if elapsed_ms == 0 {
        return None;
    }
    let (prx, ptx) = sum_rx_tx(prev);
    let (nrx, ntx) = sum_rx_tx(next);
    if nrx < prx || ntx < ptx {
        return None;
    }
    let secs = (elapsed_ms as f64) / 1000.0;
    Some(NetRate {
        rx_bps: ((nrx - prx) as f64) / secs,
        tx_bps: ((ntx - ptx) as f64) / secs,
    })
}

/// Formats CPU percent for the bar.
pub fn cpu_label(p: f64) -> String {
    format!("{}%", p.round() as u32)
}

/// Formats memory percent for the bar.
pub fn mem_label(p: f64) -> String {
    format!("{}%", p.round() as u32)
}

/// Formats battery percent for the bar.
pub fn bat_label(bat: &Battery) -> String {
    if bat.charging {
        format!("{}%+", bat.percent)
    } else {
        format!("{}%", bat.percent)
    }
}

fn compact_bytes(v: f64) -> String {
    if v >= 1_000_000.0 {
        format!("{:.1}M", v / 1_000_000.0)
    } else if v >= 1_000.0 {
        format!("{:.1}K", v / 1_000.0)
    } else {
        format!("{}", v.round() as u64)
    }
}

/// Formats combined netdev throughput.
pub fn net_label(rate: &NetRate) -> String {
    let total = rate.rx_bps + rate.tx_bps;
    compact_bytes(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battery_charging() {
        let b = parse_battery("74", "Charging").unwrap();
        assert!(b.charging);
        assert_eq!(bat_label(&b), "74%+");
    }

    #[test]
    fn cpu_line() {
        let c = parse_cpu("cpu  100 10 20 70 0").unwrap();
        assert_eq!(c.user, 100);
    }

    #[test]
    fn net_label_k() {
        let r = NetRate {
            rx_bps: 800.0,
            tx_bps: 400.0,
        };
        assert_eq!(net_label(&r), "1.2K");
    }

    #[test]
    fn mem_percent_calc() {
        let m = Memory {
            total_kib: 100,
            available_kib: 66,
        };
        assert_eq!(mem_label(mem_percent(&m)), "34%");
    }
}
