//! The WinWing ViperAce ICP (USB 4098:bf06): its own DED shows the flown
//! aircraft's, or the campaign's status (`mirror`).
//! UNVERIFIED: written without the device, after the open DedSharp project's protocol (C#,
//! MIT licence, Byron Roosa, github.com/broosa/DedSharp).
//!
//! The display is 200 x 65 pixels, a bit each. A frame is two commands: write the display's
//! memory (a 4-byte header, then the rows, 25 bytes each, bit i of byte k the column 8k + i),
//! then refresh it. Each command is the product id, its kind, a time stamp (0xffff), a zero
//! byte, its data's length (little-endian 32-bit words) and the data. The commands' bytes go in
//! 64-byte HID output reports: report id 0xf0, an operation (0; 2 the one-off greeting sent
//! when the device is opened), a sequence number counting up from 1, the payload's length and
//! up to 60 bytes of it.
//!
//! A worker thread finds the device (Linux: its hidraw node; Windows: its HID interface),
//! writes each new frame (at most ten a second) and looks for it again every two seconds while
//! it is away. Its buttons are a joystick's, bound like any other (`ButtonTarget::Viper`; the
//! bindings dialog's MFD PANELS page has ASSIGN ICP).

use super::ded::Ded;
use crate::canvas::Canvas;
use crate::font::Fonts;
use bevy::prelude::*;

// (Looked for on Linux and Windows only.)
#[cfg_attr(not(any(target_os = "linux", windows)), allow(dead_code))]
pub const VID: u16 = 0x4098;
pub const PID: u16 = 0xbf06;
const WIDTH: usize = 200;
const HEIGHT: usize = 65;
const ROW_BYTES: usize = WIDTH / 8;
const REPORT_LEN: usize = 64;
const PAYLOAD: usize = 60;
const REPORT_ID: u8 = 0xf0;
const CMD_WRITE: u32 = 0x102;
const CMD_REFRESH: u32 = 0x103;
/// Seconds between frames at least, and between unchanged frames at most (so a device
/// plugged in late shows the page).
const MIN_GAP: f32 = 0.1;
const KEEPALIVE: f32 = 5.0;

/// A page as the display draws it (1: lit). The cells are 8 pixels across (the flight font
/// doubled) on lines 13 apart.
fn picture(ded: &Ded, fonts: &Fonts) -> Canvas {
    let mut c = Canvas::new(WIDTH, HEIGHT);
    super::ded::draw_pitched(&mut c, fonts, ded, 4, 2, 2, 13, 1, 0);
    c
}

/// Preview aid: with `SM89_A6_PNG=<dir>` set, keeps a page's picture there.
pub(super) fn preview(ded: &Ded, fonts: &Fonts, name: &'static str) {
    let mut lut = [u32::from_le_bytes([0, 0, 0, 255]); 256];
    lut[1] = u32::from_le_bytes([120, 255, 120, 255]);
    crate::intruder::dump_png(&picture(ded, fonts), &lut, name);
}

/// The display's memory for a page: the 4-byte header, then the rows.
pub fn bitmap(ded: &Ded, fonts: &Fonts) -> Vec<u8> {
    let c = picture(ded, fonts);
    let mut out = vec![0u8; 4 + HEIGHT * ROW_BYTES];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            if c.px[y * WIDTH + x] != 0 {
                out[4 + y * ROW_BYTES + x / 8] |= 1 << (x % 8);
            }
        }
    }
    out
}

/// A command's bytes.
fn command(kind: u32, data: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(17 + data.len());
    v.extend_from_slice(&(PID as u32).to_le_bytes());
    v.extend_from_slice(&kind.to_le_bytes());
    v.extend_from_slice(&0xffffu32.to_le_bytes());
    v.push(0);
    v.extend_from_slice(&(data.len() as u32).to_le_bytes());
    v.extend_from_slice(data);
    v
}

/// A frame's commands: the display's memory written, then refreshed.
pub fn frame(bitmap: &[u8]) -> Vec<u8> {
    [command(CMD_WRITE, bitmap), command(CMD_REFRESH, &[0])].concat()
}

fn report(op: u8, seq: u8, payload: &[u8]) -> [u8; REPORT_LEN] {
    let mut r = [0u8; REPORT_LEN];
    r[0] = REPORT_ID;
    r[1] = op;
    r[2] = seq;
    r[3] = payload.len() as u8;
    r[4..4 + payload.len()].copy_from_slice(payload);
    r
}

/// The greeting sent when the device is opened.
fn greeting() -> [u8; REPORT_LEN] {
    report(2, 0, &[0])
}

/// The reports carrying `bytes`, numbered on from `seq`.
pub fn reports(bytes: &[u8], seq: &mut u8) -> Vec<[u8; REPORT_LEN]> {
    bytes
        .chunks(PAYLOAD)
        .map(|chunk| {
            let r = report(0, *seq, chunk);
            *seq = seq.wrapping_add(1);
            r
        })
        .collect()
}

/// The output's state: the page to show (`mirror` writes it), the worker's channel (started at
/// the first frame), the page last sent and when.
#[derive(Resource, Default)]
pub struct DedOutput {
    pub(super) page: Ded,
    tx: Option<std::sync::mpsc::Sender<Vec<u8>>>,
    sent: Option<Ded>,
    at: f32,
}

/// The output is on (`InputConfig::icp_ded`), on a system that has it.
pub(super) fn wanted(config: Res<crate::hotas::InputConfig>) -> bool {
    cfg!(any(target_os = "linux", windows)) && config.icp_ded
}

/// Sends the page to the device when it changes.
pub(super) fn send(fonts: Res<Fonts>, time: Res<Time<Real>>, mut out: ResMut<DedOutput>) {
    let now = time.elapsed_secs();
    let changed = out.sent.as_ref() != Some(&out.page);
    if now - out.at < MIN_GAP || !changed && now - out.at < KEEPALIVE {
        return;
    }
    let bytes = frame(&bitmap(&out.page, &fonts));
    preview(&out.page, &fonts, "icp");
    let tx = out.tx.get_or_insert_with(|| {
        let (tx, rx) = std::sync::mpsc::channel();
        if let Err(e) = std::thread::Builder::new().name("icp ded".into()).spawn(move || worker(rx))
        {
            warn!("ICP DED: no worker thread: {e}");
        }
        tx
    });
    if tx.send(bytes).is_err() {
        return;
    }
    out.sent = Some(out.page.clone());
    out.at = now;
}

/// Writes the frames to the device, finding it when it is away.
fn worker(rx: std::sync::mpsc::Receiver<Vec<u8>>) {
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::{Duration, Instant};
    let mut device: Option<io::Device> = None;
    let mut last: Option<Vec<u8>> = None;
    let mut looked: Option<Instant> = None;
    let mut seq = 1u8;
    let mut told = false;
    loop {
        let mut fresh = match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(f) => Some(f),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        while let Ok(f) = rx.try_recv() {
            fresh = Some(f);
        }
        let arrived = fresh.is_some();
        if let Some(f) = fresh {
            last = Some(f);
        }
        let mut send_last = false;
        if device.is_none() && looked.is_none_or(|t| t.elapsed() >= Duration::from_secs(2)) {
            looked = Some(Instant::now());
            match io::open(&greeting()) {
                Ok(Some(d)) => {
                    info!("ICP DED: WinWing ViperAce ICP found");
                    device = Some(d);
                    send_last = true;
                    told = false;
                }
                Ok(None) => {}
                Err(e) if !told => {
                    warn!("ICP DED: the WinWing ViperAce ICP can't be written to: {e}");
                    told = true;
                }
                Err(_) => {}
            }
        }
        if let (Some(d), Some(f)) = (device.as_mut(), last.as_ref())
            && (send_last || arrived)
        {
            for r in reports(f, &mut seq) {
                if let Err(e) = d.write(&r) {
                    info!("ICP DED: the device went away: {e}");
                    device = None;
                    break;
                }
            }
        }
    }
}

#[cfg(target_os = "linux")]
mod io {
    use std::io::Write;

    pub struct Device(std::fs::File);

    impl Device {
        pub fn write(&mut self, r: &[u8]) -> std::io::Result<()> {
            self.0.write_all(r)
        }
    }

    /// The device's hidraw node that takes the greeting; None if it is not plugged in. A node
    /// found but not writable is an error (a udev rule giving the seat's user access is
    /// needed).
    pub fn open(greeting: &[u8]) -> Result<Option<Device>, String> {
        let want = format!("HID_ID=0003:{:08X}:{:08X}", super::VID, super::PID);
        let Ok(dir) = std::fs::read_dir("/sys/class/hidraw") else { return Ok(None) };
        let mut denied = None;
        for entry in dir.flatten() {
            let uevent = std::fs::read_to_string(entry.path().join("device/uevent"));
            if !uevent.is_ok_and(|u| u.lines().any(|l| l.eq_ignore_ascii_case(&want))) {
                continue;
            }
            let node = std::path::Path::new("/dev").join(entry.file_name());
            match std::fs::OpenOptions::new().write(true).open(&node) {
                Ok(mut f) => {
                    if f.write_all(greeting).is_ok() {
                        return Ok(Some(Device(f)));
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                    denied = Some(format!(
                        "{}: permission denied (add a udev rule: \
                         SUBSYSTEM==\"hidraw\", ATTRS{{idVendor}}==\"4098\", \
                         ATTRS{{idProduct}}==\"bf06\", TAG+=\"uaccess\")",
                        node.display()
                    ));
                }
                Err(_) => {}
            }
        }
        denied.map_or(Ok(None), Err)
    }
}

#[cfg(windows)]
mod io {
    use std::io::Write;
    use std::os::windows::io::FromRawHandle;
    use windows_sys::Win32::Foundation::{GENERIC_WRITE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };

    pub struct Device(std::fs::File);

    impl Device {
        pub fn write(&mut self, r: &[u8]) -> std::io::Result<()> {
            self.0.write_all(r)
        }
    }

    /// The device's HID interface that takes the greeting; None if it is not plugged in.
    pub fn open(greeting: &[u8]) -> Result<Option<Device>, String> {
        for path in crate::hotas::windows_hid::paths(super::VID, super::PID) {
            // SAFETY: a NUL-terminated path from SetupAPI; the handle opened is owned by the
            // file from here on (closed when it drops).
            let file = unsafe {
                let handle = CreateFileW(
                    path.as_ptr(),
                    GENERIC_WRITE,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    std::ptr::null(),
                    OPEN_EXISTING,
                    0,
                    std::ptr::null_mut(),
                );
                if handle == INVALID_HANDLE_VALUE {
                    continue;
                }
                std::fs::File::from_raw_handle(handle)
            };
            let mut d = Device(file);
            if d.write(greeting).is_ok() {
                return Ok(Some(d));
            }
        }
        Ok(None)
    }
}

/// Elsewhere (the browser, Android): never a device.
#[cfg(not(any(target_os = "linux", windows)))]
mod io {
    pub struct Device;

    impl Device {
        pub fn write(&mut self, _: &[u8]) -> std::io::Result<()> {
            Ok(())
        }
    }

    pub fn open(_: &[u8]) -> Result<Option<Device>, String> {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame's commands and reports as the device takes them.
    #[test]
    fn frames_and_reports() {
        let fonts = Fonts::builtin();
        let mut ded = Ded::default();
        let b = bitmap(&ded, &fonts);
        assert_eq!(b.len(), 4 + 65 * 25);
        assert!(b.iter().all(|&x| x == 0), "a blank page is dark");
        ded.put_inverse(0, 0, "1");
        let b = bitmap(&ded, &fonts);
        // The inverse cell lights the top left corner's pixels, bit 0 the first column.
        assert!(b[4 + 2 * 25] & 0b1000 != 0);
        let f = frame(&b);
        assert_eq!(f.len(), 17 + b.len() + 17 + 1);
        assert_eq!(&f[..4], &[0x06, 0xbf, 0, 0]);
        assert_eq!(&f[4..8], &[0x02, 0x01, 0, 0]);
        assert_eq!(&f[8..12], &[0xff, 0xff, 0, 0]);
        assert_eq!(f[12], 0);
        assert_eq!(u32::from_le_bytes(f[13..17].try_into().unwrap()) as usize, b.len());
        let refresh = &f[17 + b.len()..];
        assert_eq!(&refresh[4..8], &[0x03, 0x01, 0, 0]);
        let mut seq = 1;
        let r = reports(&f, &mut seq);
        assert_eq!(r.len(), f.len().div_ceil(60));
        assert_eq!(&r[0][..4], &[0xf0, 0, 1, 60]);
        assert_eq!(&r[0][4..64], &f[..60]);
        let tail = f.len() % 60;
        assert_eq!(r.last().unwrap()[3] as usize, if tail == 0 { 60 } else { tail });
        assert_eq!(seq as usize, 1 + r.len());
        assert_eq!(&greeting()[..5], &[0xf0, 2, 0, 1, 0]);
    }
}
