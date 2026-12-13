//! Linux joysticks gilrs leaves out. gilrs takes a device only with a button and at least two
//! axes, so a buttons-only one (an MFD bezel like Winwing's, a button box) never reaches it.
//! These are read straight from their evdev nodes (/dev/input/event*), with the codes gilrs
//! would give them (event type << 16 | code), so bindings and built-in layouts work the same.

use std::collections::HashSet;
use std::fs::{File, OpenOptions};
use std::io::ErrorKind;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use bevy::log::{info, warn};

const EV_SYN: u16 = 0x00;
const EV_KEY: u16 = 0x01;
const EV_REL: u16 = 0x02;
const EV_ABS: u16 = 0x03;
const SYN_DROPPED: u16 = 3;
/// KEY_MAX 0x2ff, ABS_MAX 0x3f, EV_MAX 0x1f: their bit arrays' bytes.
const KEY_BYTES: usize = 0x300 / 8;
const ABS_BYTES: usize = 0x40 / 8;
const EV_BYTES: usize = 0x20 / 8;
/// The joystick buttons the kernel's hid-input gives a joystick or gamepad: BTN_JOYSTICK to
/// BTN_DIGI (the first 16 of each), then BTN_TRIGGER_HAPPY up to KEY_MAX.
const JOYSTICK_BUTTONS: [std::ops::Range<u16>; 2] = [0x120..0x140, 0x2c0..0x300];
/// How often /dev/input is looked through for new devices.
const SCAN_EVERY: Duration = Duration::from_secs(2);

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct InputId {
    bustype: u16,
    vendor: u16,
    product: u16,
    version: u16,
}

/// `struct input_absinfo`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct AbsInfo {
    value: i32,
    minimum: i32,
    maximum: i32,
    fuzz: i32,
    flat: i32,
    resolution: i32,
}

const fn ioc(nr: u32, size: usize) -> u32 {
    const READ: u32 = 2;
    (READ << 30) | ((size as u32) << 16) | ((b'E' as u32) << 8) | nr
}
const EVIOCGID: u32 = ioc(0x02, size_of::<InputId>());
const fn eviocgname(len: usize) -> u32 {
    ioc(0x06, len)
}
const EVIOCGKEY: u32 = ioc(0x18, KEY_BYTES);
const fn eviocgbit(ev: u16, len: usize) -> u32 {
    ioc(0x20 + ev as u32, len)
}
const fn eviocgabs(abs: u16) -> u32 {
    ioc(0x40 + abs as u32, size_of::<AbsInfo>())
}

fn bit(bits: &[u8], b: u16) -> bool {
    bits.get(b as usize / 8).is_some_and(|byte| byte & (1 << (b % 8)) != 0)
}

fn set_bits(bits: &[u8]) -> impl Iterator<Item = u16> + '_ {
    (0..(bits.len() * 8) as u16).filter(|&b| bit(bits, b))
}

/// An axis as gilrs scales it: min..max to -1..1, an odd range centred on 0.
fn axis_value(min: i32, max: i32, value: i32) -> f32 {
    let mut range = max as f32 - min as f32;
    let mut v = value as f32 - min as f32;
    if max.checked_sub(min).is_some_and(|r| r % 2 == 1) {
        range += 1.0;
        v += 1.0;
    }
    if range <= 0.0 {
        return 0.0;
    }
    (v / range * 2.0 - 1.0).clamp(-1.0, 1.0)
}

/// What a device's capabilities make it: a joystick gilrs would leave out (`Some`, its
/// buttons), else `None`. gilrs drops a joystick with fewer than two axes; one with more is
/// its, and a mouse or a keyboard has no joystick buttons.
fn buttons_only(keys: &[u8], abs: &[u8], has_rel: bool) -> Option<Vec<u16>> {
    if has_rel || set_bits(abs).count() >= 2 {
        return None;
    }
    let buttons: Vec<u16> =
        set_bits(keys).filter(|b| JOYSTICK_BUTTONS.iter().any(|r| r.contains(b))).collect();
    (!buttons.is_empty()).then_some(buttons)
}

/// A change on a buttons-only device, for `Hotas` to apply.
pub enum Change {
    Connected {
        id: u32,
        name: String,
        usb_id: Option<(u16, u16)>,
        path: PathBuf,
    },
    Disconnected(u32),
    /// A button (gilrs' code) went down or up.
    Button(u32, u32, bool),
    /// An axis (gilrs' code) moved, -1..1.
    Axis(u32, u32, f32),
}

struct Node {
    id: u32,
    name: String,
    usb_id: Option<(u16, u16)>,
    path: PathBuf,
    /// The node's inode: a node number taken again by another device is another node.
    ino: u64,
    file: File,
    buttons: Vec<u16>,
    /// Its axes (none or one) and their ranges.
    axes: Vec<(u16, i32, i32)>,
}

/// The buttons-only joysticks connected.
pub struct ButtonDevices {
    open: Vec<Node>,
    /// Nodes looked at that are not buttons-only joysticks (path, inode).
    skipped: HashSet<(PathBuf, u64)>,
    last_scan: Option<Instant>,
    next_id: u32,
}

impl ButtonDevices {
    pub fn new() -> Self {
        Self { open: Vec::new(), skipped: HashSet::new(), last_scan: None, next_id: 0 }
    }

    /// Reads the devices' events, and every `SCAN_EVERY` looks for new devices.
    pub fn poll(&mut self, out: &mut Vec<Change>) {
        let now = Instant::now();
        if self.last_scan.is_none_or(|t| now.duration_since(t) >= SCAN_EVERY) {
            self.last_scan = Some(now);
            self.scan(out);
        }
        let mut gone = Vec::new();
        for (i, node) in self.open.iter().enumerate() {
            if !node.read(out) {
                gone.push(i);
            }
        }
        for i in gone.into_iter().rev() {
            let node = self.open.remove(i);
            info!("joystick: {} disconnected", node.path.display());
            out.push(Change::Disconnected(node.id));
        }
    }

    fn scan(&mut self, out: &mut Vec<Change>) {
        let Ok(dir) = std::fs::read_dir("/dev/input") else { return };
        let mut paths: Vec<_> = dir
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("event")))
            .collect();
        paths.sort();
        let mut seen = HashSet::new();
        for path in paths {
            let Ok(meta) = std::fs::metadata(&path) else { continue };
            let key = (path.clone(), meta.ino());
            seen.insert(key.clone());
            if self.skipped.contains(&key)
                || self.open.iter().any(|n| (&n.path, n.ino) == (&key.0, key.1))
            {
                continue;
            }
            match open(&path, meta.ino(), self.next_id) {
                Ok(Some(node)) => {
                    info!(
                        "joystick: {} at {} has {} buttons and {} axes: read from evdev",
                        node.name,
                        path.display(),
                        node.buttons.len(),
                        node.axes.len()
                    );
                    out.push(Change::Connected {
                        id: node.id,
                        name: node.name.clone(),
                        usb_id: node.usb_id,
                        path: path.clone(),
                    });
                    self.next_id += 1;
                    self.open.push(node);
                }
                Ok(None) => {
                    self.skipped.insert(key);
                }
                // Not the player's (a keyboard, a mouse): no access. A joystick's node can
                // be too for a moment, until udev gives the player access, so it's tried again.
                Err(e) if e.kind() == ErrorKind::PermissionDenied => {}
                Err(e) => warn!("joystick: {}: {e}", path.display()),
            }
        }
        self.skipped.retain(|k| seen.contains(k));
    }
}

/// Opens a node if it is a buttons-only joystick.
fn open(path: &Path, ino: u64, id: u32) -> std::io::Result<Option<Node>> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC)
        .open(path)?;
    let fd = file.as_raw_fd();
    let mut evs = [0u8; EV_BYTES];
    let mut keys = [0u8; KEY_BYTES];
    let mut abs = [0u8; ABS_BYTES];
    // SAFETY: EVIOCGBIT fills at most the given length.
    unsafe {
        if libc::ioctl(fd, eviocgbit(0, EV_BYTES) as _, evs.as_mut_ptr()) < 0 {
            return Ok(None);
        }
        if bit(&evs, EV_KEY) {
            libc::ioctl(fd, eviocgbit(EV_KEY, KEY_BYTES) as _, keys.as_mut_ptr());
        }
        if bit(&evs, EV_ABS) {
            libc::ioctl(fd, eviocgbit(EV_ABS, ABS_BYTES) as _, abs.as_mut_ptr());
        }
    }
    let Some(buttons) = buttons_only(&keys, &abs, bit(&evs, EV_REL)) else { return Ok(None) };
    let axes = set_bits(&abs)
        .filter_map(|a| {
            let mut info = AbsInfo::default();
            // SAFETY: EVIOCGABS fills an input_absinfo.
            (unsafe { libc::ioctl(fd, eviocgabs(a) as _, &mut info) } >= 0).then_some((
                a,
                info.minimum,
                info.maximum,
            ))
        })
        .collect();
    let mut input_id = InputId::default();
    // SAFETY: EVIOCGID fills an input_id.
    let usb_id = (unsafe { libc::ioctl(fd, EVIOCGID as _, &mut input_id) } >= 0)
        .then_some((input_id.vendor, input_id.product));
    let mut raw = [0u8; 128];
    // SAFETY: EVIOCGNAME writes at most `raw.len()` bytes.
    let n = unsafe { libc::ioctl(fd, eviocgname(raw.len()) as _, raw.as_mut_ptr()) };
    let name = (n > 0)
        .then(|| {
            let len = raw.iter().position(|&c| c == 0).unwrap_or(raw.len());
            String::from_utf8_lossy(&raw[..len]).trim().to_string()
        })
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| path.display().to_string());
    Ok(Some(Node { id, name, usb_id, path: path.to_owned(), ino, file, buttons, axes }))
}

fn code(kind: u16, code: u16) -> u32 {
    (u32::from(kind) << 16) | u32::from(code)
}

impl Node {
    /// Reads the events waiting. False when the device is gone.
    fn read(&self, out: &mut Vec<Change>) -> bool {
        const SIZE: usize = size_of::<libc::input_event>();
        let mut buf = [0u8; SIZE * 64];
        loop {
            // SAFETY: reads at most `buf.len()` bytes into it.
            let n =
                unsafe { libc::read(self.file.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) };
            if n < 0 {
                let e = std::io::Error::last_os_error();
                return matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted);
            }
            if n == 0 {
                return false;
            }
            for chunk in buf[..n as usize].as_chunks::<SIZE>().0 {
                // SAFETY: the kernel writes whole input_events; read unaligned from the buffer.
                let ev: libc::input_event =
                    unsafe { std::ptr::read_unaligned(chunk.as_ptr().cast()) };
                match ev.type_ {
                    EV_KEY if self.buttons.contains(&ev.code) => {
                        out.push(Change::Button(self.id, code(EV_KEY, ev.code), ev.value != 0));
                    }
                    EV_ABS => {
                        if let Some(&(_, min, max)) = self.axes.iter().find(|a| a.0 == ev.code) {
                            let v = axis_value(min, max, ev.value);
                            out.push(Change::Axis(self.id, code(EV_ABS, ev.code), v));
                        }
                    }
                    // Events were lost: the buttons as they are now.
                    EV_SYN if ev.code == SYN_DROPPED => self.resync(out),
                    _ => {}
                }
            }
            if (n as usize) < buf.len() {
                return true;
            }
        }
    }

    fn resync(&self, out: &mut Vec<Change>) {
        let mut keys = [0u8; KEY_BYTES];
        // SAFETY: EVIOCGKEY fills at most KEY_BYTES bytes.
        if unsafe { libc::ioctl(self.file.as_raw_fd(), EVIOCGKEY as _, keys.as_mut_ptr()) } < 0 {
            return;
        }
        for &b in &self.buttons {
            out.push(Change::Button(self.id, code(EV_KEY, b), bit(&keys, b)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bits<const N: usize>(set: &[u16]) -> [u8; N] {
        let mut out = [0u8; N];
        for &b in set {
            out[b as usize / 8] |= 1 << (b % 8);
        }
        out
    }

    #[test]
    fn only_joysticks_gilrs_drops() {
        let none: [u8; ABS_BYTES] = [0; ABS_BYTES];
        // An MFD bezel: 16 joystick buttons, then BTN_TRIGGER_HAPPY ones, no axes.
        let mfd: Vec<u16> = (0x120..0x130).chain(0x2c0..0x2cc).collect();
        let keys = bits::<KEY_BYTES>(&mfd);
        assert_eq!(buttons_only(&keys, &none, false), Some(mfd));
        // One axis (a button box's knob) still isn't enough for gilrs.
        let one = bits::<ABS_BYTES>(&[0x00]);
        assert!(buttons_only(&keys, &one, false).is_some());
        // A stick with two axes is gilrs'.
        let two = bits::<ABS_BYTES>(&[0x00, 0x01]);
        assert_eq!(buttons_only(&keys, &two, false), None);
        // A keyboard (KEY_A, KEY_ENTER) and a mouse (BTN_LEFT with relative axes) are not.
        assert_eq!(buttons_only(&bits::<KEY_BYTES>(&[30, 28]), &none, false), None);
        assert_eq!(buttons_only(&bits::<KEY_BYTES>(&[0x110, 0x111]), &none, true), None);
    }

    #[test]
    fn axes_scale_as_gilrs() {
        assert_eq!(axis_value(0, 255, 127), 0.0);
        assert!(axis_value(0, 255, 0) < -0.99);
        assert_eq!(axis_value(-1, 1, 1), 1.0);
        assert_eq!(axis_value(5, 5, 5), 0.0);
    }

    #[test]
    fn codes_as_gilrs() {
        // gilrs' EvCode::into_u32 for BTN_TRIGGER (EV_KEY 0x120).
        assert_eq!(code(EV_KEY, 0x120), 0x1_0120);
    }
}
