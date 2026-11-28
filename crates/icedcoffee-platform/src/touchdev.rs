//! Parser for `/proc/bus/input/devices` text.

/// One input device block from the proc file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputDevice {
    /// Human-readable device name.
    pub name: String,
    /// `B: PROP=` hex value when present.
    pub prop: Option<u32>,
    /// Raw `H: Handlers=` line value.
    pub handlers: String,
}

fn parse_prop_hex(rest: &str) -> Option<u32> {
    let token = rest.split_whitespace().next()?;
    u32::from_str_radix(token.trim_start_matches("0x"), 16).ok()
}

fn push_device(
    devices: &mut Vec<InputDevice>,
    name: Option<String>,
    prop: Option<u32>,
    handlers: Option<String>,
) {
    if name.is_none() && prop.is_none() && handlers.is_none() {
        return;
    }
    devices.push(InputDevice {
        name: name.unwrap_or_default(),
        prop,
        handlers: handlers.unwrap_or_default(),
    });
}

/// Parses the full text of `/proc/bus/input/devices`.
pub fn parse_input_devices(text: &str) -> Vec<InputDevice> {
    let mut devices = Vec::new();
    let mut name: Option<String> = None;
    let mut prop: Option<u32> = None;
    let mut handlers: Option<String> = None;

    for line in text.lines() {
        if line.starts_with("I:") {
            push_device(&mut devices, name.take(), prop.take(), handlers.take());
            name = None;
            prop = None;
            handlers = None;
            continue;
        }
        if let Some(rest) = line.strip_prefix("N: Name=") {
            let trimmed = rest.trim().trim_matches('"');
            name = Some(trimmed.to_owned());
        } else if line.starts_with("B:") {
            if let Some(hex) = line.split("PROP=").nth(1) {
                prop = parse_prop_hex(hex);
            }
        } else if let Some(rest) = line.strip_prefix("H: Handlers=") {
            handlers = Some(rest.trim().to_owned());
        }
    }
    push_device(&mut devices, name, prop, handlers);
    devices
}

/// Returns true when bit 1 (`INPUT_PROP_DIRECT`) is set in `prop`.
pub fn is_direct_touch(prop: u32) -> bool {
    prop & (1 << 1) != 0
}

/// Returns devices that report direct touch input.
pub fn touchscreens(devices: &[InputDevice]) -> Vec<&InputDevice> {
    devices
        .iter()
        .filter(|d| d.prop.is_some_and(is_direct_touch))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
I: Bus=0019 Vendor=0000 Product=0000 Version=0000
N: Name=\"Goodix Capacitive TouchScreen\"
B: PROP=2
H: Handlers=event5
I: Bus=0003 Vendor=046d Product=0000 Version=0000
N: Name=\"Logitech Touchpad\"
B: PROP=0
H: Handlers=mouse0 event6
";

    #[test]
    fn parse_two_devices() {
        let devices = parse_input_devices(SAMPLE);
        assert_eq!(devices.len(), 2);
        assert_eq!(devices[0].name, "Goodix Capacitive TouchScreen");
        assert_eq!(devices[0].prop, Some(2));
        assert_eq!(devices[1].name, "Logitech Touchpad");
        assert_eq!(devices[1].prop, Some(0));
    }

    #[test]
    fn touchscreens_excludes_touchpad() {
        let devices = parse_input_devices(SAMPLE);
        let ts = touchscreens(&devices);
        assert_eq!(ts.len(), 1);
        assert!(ts[0].name.contains("TouchScreen"));
    }

    #[test]
    fn is_direct_touch_bit() {
        assert!(is_direct_touch(2));
        assert!(!is_direct_touch(0));
        assert!(!is_direct_touch(1));
    }
}
