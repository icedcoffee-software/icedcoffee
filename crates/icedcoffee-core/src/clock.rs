//! strftime-style clock formatting without external time crates.

use thiserror::Error;

/// Clock format error.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ClockError {
    /// Unknown format token.
    #[error("invalid format token")]
    InvalidToken,
}

const WEEKDAY: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
const MONTH: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Civil date parts after applying offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Civil {
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
    weekday: usize,
}

fn civil_from_days(z: i64) -> Civil {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + 3 - 12 * (mp / 10);
    let year = (y + mp / 10) as i32;
    let weekday = (z.rem_euclid(7)) as usize;
    Civil {
        year,
        month: m as u32,
        day: d as u32,
        hour: 0,
        minute: 0,
        second: 0,
        weekday,
    }
}

fn unix_to_civil(unix_secs: i64, offset_min: i32) -> Civil {
    let adjusted = unix_secs + i64::from(offset_min) * 60;
    let days = adjusted.div_euclid(86_400);
    let tod = adjusted.rem_euclid(86_400);
    let hour = (tod / 3600) as u32;
    let minute = ((tod % 3600) / 60) as u32;
    let second = (tod % 60) as u32;
    let mut civil = civil_from_days(days);
    civil.weekday = (days.rem_euclid(7)) as usize;
    civil.hour = hour;
    civil.minute = minute;
    civil.second = second;
    civil
}

fn pad2(n: u32) -> String {
    format!("{n:02}")
}

fn pad4(n: i32) -> String {
    format!("{n:04}")
}

/// Formats `unix_secs` with `offset_min` using a restricted strftime dialect.
pub fn format_clock(format: &str, unix_secs: i64, offset_min: i32) -> Result<String, ClockError> {
    let civil = unix_to_civil(unix_secs, offset_min);
    let mut out = String::new();
    let bytes = format.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 1 >= bytes.len() {
                return Err(ClockError::InvalidToken);
            }
            match bytes[i + 1] as char {
                '%' => {
                    out.push('%');
                    i += 2;
                }
                'H' => {
                    out.push_str(&pad2(civil.hour));
                    i += 2;
                }
                'M' => {
                    out.push_str(&pad2(civil.minute));
                    i += 2;
                }
                'S' => {
                    out.push_str(&pad2(civil.second));
                    i += 2;
                }
                'd' => {
                    out.push_str(&pad2(civil.day));
                    i += 2;
                }
                'm' => {
                    out.push_str(&pad2(civil.month));
                    i += 2;
                }
                'Y' => {
                    out.push_str(&pad4(civil.year));
                    i += 2;
                }
                'a' => {
                    out.push_str(WEEKDAY[civil.weekday]);
                    i += 2;
                }
                'b' => {
                    let idx = civil.month.saturating_sub(1) as usize;
                    if idx < 12 {
                        out.push_str(MONTH[idx]);
                    }
                    i += 2;
                }
                'p' => {
                    if civil.hour < 12 {
                        out.push_str("AM");
                    } else {
                        out.push_str("PM");
                    }
                    i += 2;
                }
                _ => return Err(ClockError::InvalidToken),
            }
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_date() {
        let s = format_clock("%Y-%m-%d", 0, 0).unwrap();
        assert_eq!(s, "1970-01-01");
    }

    #[test]
    fn epoch_weekday() {
        let s = format_clock("%a", 0, 0).unwrap();
        assert_eq!(s, "Thu");
    }

    #[test]
    fn epoch_time() {
        let s = format_clock("%H:%M", 0, 0).unwrap();
        assert_eq!(s, "00:00");
    }

    #[test]
    fn offset_moves_hour() {
        let s = format_clock("%H", 0, 60).unwrap();
        assert_eq!(s, "01");
    }

    #[test]
    fn recent_date() {
        let s = format_clock("%Y-%m-%d", 1_700_000_000, 0).unwrap();
        assert_eq!(s, "2023-11-14");
    }

    #[test]
    fn reject_bad_token() {
        assert_eq!(format_clock("%q", 0, 0), Err(ClockError::InvalidToken));
    }
}
