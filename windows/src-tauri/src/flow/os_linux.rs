// Flow dictation on Linux. On X11: the key through XInput 2's raw key events
// (they reach every client without grabbing anything, so no key is ever taken
// away from an app), the paste through XTest, and the app in front from the
// active window's WM_CLASS. Wayland lets no app watch the keyboard: there the
// key goes through the desktop's GlobalShortcuts portal (see wayland.rs).

use std::os::fd::AsRawFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::{Duration, Instant};

use x11rb::connection::Connection;
use x11rb::protocol::xinput::{self, ConnectionExt as _};
use x11rb::protocol::xproto::{self, AtomEnum, ConnectionExt as _};
use x11rb::protocol::xtest::ConnectionExt as _;
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

use super::logic::{Combo, ComboEdge};
use super::KeyEvent;

// Keysyms (X11/keysymdef.h).
const XK_SHIFT_L: u32 = 0xffe1;
const XK_SHIFT_R: u32 = 0xffe2;
const XK_CONTROL_L: u32 = 0xffe3;
const XK_CONTROL_R: u32 = 0xffe4;
const XK_ALT_L: u32 = 0xffe9;
const XK_ALT_R: u32 = 0xffea;
const XK_SUPER_L: u32 = 0xffeb;
const XK_SUPER_R: u32 = 0xffec;
const XK_ISO_LEVEL3_SHIFT: u32 = 0xfe03;
const XK_ESCAPE: u32 = 0xff1b;
const XK_V: u32 = 0x0076;

/// Whether this session is Wayland (where X11 sees only XWayland's windows).
pub fn is_wayland() -> bool {
    std::env::var("XDG_SESSION_TYPE").map(|v| v.eq_ignore_ascii_case("wayland")).unwrap_or(false)
        || std::env::var_os("WAYLAND_DISPLAY").is_some()
}

/// The keyboard map: keycode → its keysyms.
struct Keymap {
    min: u8,
    per: usize,
    syms: Vec<u32>,
}

impl Keymap {
    fn read(conn: &RustConnection) -> Option<Keymap> {
        let setup = conn.setup();
        let (min, max) = (setup.min_keycode, setup.max_keycode);
        let reply = conn.get_keyboard_mapping(min, max - min + 1).ok()?.reply().ok()?;
        Some(Keymap { min, per: reply.keysyms_per_keycode as usize, syms: reply.keysyms })
    }

    fn syms(&self, keycode: u32) -> &[u32] {
        let i = keycode.saturating_sub(self.min as u32) as usize * self.per;
        self.syms.get(i..i + self.per).unwrap_or(&[])
    }

    fn has(&self, keycode: u32, sym: u32) -> bool {
        self.syms(keycode).contains(&sym)
    }

    fn keycode(&self, sym: u32) -> Option<u8> {
        (0..self.syms.len() / self.per.max(1)).find(|&k| self.syms[k * self.per..(k + 1) * self.per].first() == Some(&sym)).map(|k| k as u8 + self.min)
    }

    fn is_modifier(&self, keycode: u32) -> bool {
        self.syms(keycode).iter().any(|&s| (0xffe1..=0xffee).contains(&s) || s == XK_ISO_LEVEL3_SHIFT || s == 0xff7e)
    }
}

pub struct KeyListener {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Drop for KeyListener {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

pub fn keys_supported() -> Result<(), &'static str> {
    if is_wayland() {
        Err("wayland")
    } else if std::env::var_os("DISPLAY").is_none() {
        Err("no-display")
    } else {
        Ok(())
    }
}

/// A KeyboardEvent.code name → the keysyms that may stand for it (the right Alt
/// is often ISO_Level3_Shift, AltGr).
pub fn code_keysyms(code: &str) -> Option<Vec<u32>> {
    let syms = match code {
        "ControlLeft" => vec![XK_CONTROL_L],
        "ControlRight" => vec![XK_CONTROL_R],
        "AltLeft" => vec![XK_ALT_L],
        "AltRight" => vec![XK_ALT_R, XK_ISO_LEVEL3_SHIFT],
        "ShiftLeft" => vec![XK_SHIFT_L],
        "ShiftRight" => vec![XK_SHIFT_R],
        "MetaLeft" => vec![XK_SUPER_L],
        "MetaRight" => vec![XK_SUPER_R],
        "Space" => vec![0x20],
        "Backquote" => vec![0x60],
        "Insert" => vec![0xff63],
        "Pause" => vec![0xff13],
        "ScrollLock" => vec![0xff14],
        "CapsLock" => vec![0xffe5],
        "ContextMenu" => vec![0xff67],
        _ => {
            if let Some(c) = code.strip_prefix("Key").filter(|c| c.len() == 1) {
                vec![c.to_ascii_lowercase().as_bytes()[0] as u32]
            } else if let Some(d) = code.strip_prefix("Digit").filter(|d| d.len() == 1) {
                vec![d.as_bytes()[0] as u32]
            } else {
                let n: u32 = code.strip_prefix('F')?.parse().ok()?;
                if !(1..=24).contains(&n) {
                    return None;
                }
                vec![0xffbe + n - 1]
            }
        }
    };
    Some(syms)
}

/// Watches the keys `codes` (KeyboardEvent.code names), held together to dictate.
pub fn listen(codes: &[String], tx: Sender<(KeyEvent, Instant)>) -> Result<KeyListener, String> {
    let members: Vec<Vec<u32>> = codes.iter().filter_map(|c| code_keysyms(c)).collect();
    if members.is_empty() || members.len() != codes.len() {
        return Err(format!("unknown keys: {codes:?}"));
    }
    let (conn, screen) = x11rb::connect(None).map_err(|e| e.to_string())?;
    let root = conn.setup().roots[screen].root;
    let version = conn.xinput_xi_query_version(2, 0).map_err(|e| e.to_string())?.reply().map_err(|e| e.to_string())?;
    if version.major_version < 2 {
        return Err("XInput 2 is missing".into());
    }
    let mask = xinput::EventMask {
        deviceid: xinput::Device::ALL_MASTER.into(),
        mask: vec![xinput::XIEventMask::RAW_KEY_PRESS | xinput::XIEventMask::RAW_KEY_RELEASE],
    };
    conn.xinput_xi_select_events(root, &[mask]).map_err(|e| e.to_string())?;
    conn.flush().map_err(|e| e.to_string())?;
    let keymap = Keymap::read(&conn).ok_or("no keyboard map")?;
    let stop = Arc::new(AtomicBool::new(false));
    let stop_thread = stop.clone();
    let thread = std::thread::Builder::new()
        .name("coucou-flow-keys".into())
        .spawn(move || run(conn, keymap, members, tx, stop_thread))
        .map_err(|e| e.to_string())?;
    Ok(KeyListener { stop, thread: Some(thread) })
}

fn run(conn: RustConnection, keymap: Keymap, members: Vec<Vec<u32>>, tx: Sender<(KeyEvent, Instant)>, stop: Arc<AtomicBool>) {
    let fd = conn.stream().as_raw_fd();
    let member = |code: u32| members.iter().position(|syms| syms.iter().any(|&s| keymap.has(code, s)));
    let mut combo = Combo::new(members.len());
    while !stop.load(Ordering::Relaxed) {
        // Sleep in poll() until the server writes, waking now and then for `stop`.
        let mut pfd = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
        unsafe { libc::poll(&mut pfd, 1, 300) };
        loop {
            let event = match conn.poll_for_event() {
                Ok(Some(e)) => e,
                Ok(None) => break,
                Err(_) => return,
            };
            let (code, down) = match event {
                Event::XinputRawKeyPress(e) => (e.detail, true),
                Event::XinputRawKeyRelease(e) => (e.detail, false),
                _ => continue,
            };
            let now = Instant::now();
            if let Some(i) = member(code) {
                match combo.key(i, down) {
                    ComboEdge::Down | ComboEdge::Repeat => {
                        let _ = tx.send((KeyEvent::Down, now));
                    }
                    ComboEdge::Up => {
                        let _ = tx.send((KeyEvent::Up, now));
                    }
                    ComboEdge::Part | ComboEdge::Outside => {}
                }
            } else if down && keymap.has(code, XK_ESCAPE) {
                let _ = tx.send((KeyEvent::Escape, now));
            } else if down && !keymap.is_modifier(code) {
                let _ = tx.send((KeyEvent::Other, now));
            }
        }
    }
}

/// Nothing to wait for: the paste is sent once the key is up on X11.
pub fn wait_key_released(_codes: &[String]) {
    std::thread::sleep(Duration::from_millis(30));
}

/// Ctrl+V (Ctrl+Shift+V for a terminal) in the app in front: through XTest on
/// X11, through the RemoteDesktop portal on Wayland.
pub fn send_paste(shift: bool) -> Result<(), String> {
    if is_wayland() {
        return super::wayland::send_paste(shift);
    }
    let (conn, screen) = x11rb::connect(None).map_err(|e| e.to_string())?;
    let root = conn.setup().roots[screen].root;
    let keymap = Keymap::read(&conn).ok_or("no keyboard map")?;
    let ctrl = keymap.keycode(XK_CONTROL_L).ok_or("no Ctrl key")?;
    let shift_code = keymap.keycode(XK_SHIFT_L).ok_or("no Shift key")?;
    let v = keymap.keycode(XK_V).ok_or("no V key")?;
    let press = |code: u8, down: bool| {
        conn.xtest_fake_input(if down { xproto::KEY_PRESS_EVENT } else { xproto::KEY_RELEASE_EVENT }, code, 0, root, 0, 0, 0)
    };
    let mut seq = vec![(ctrl, true)];
    if shift {
        seq.push((shift_code, true));
    }
    seq.extend([(v, true), (v, false)]);
    if shift {
        seq.push((shift_code, false));
    }
    seq.push((ctrl, false));
    for (code, down) in seq {
        press(code, down).map_err(|e| e.to_string())?;
    }
    conn.sync().map_err(|e| e.to_string())?;
    Ok(())
}

fn atom(conn: &RustConnection, name: &str) -> Option<u32> {
    Some(conn.intern_atom(false, name.as_bytes()).ok()?.reply().ok()?.atom)
}

/// WM_CLASS's class ("Slack", "gnome-terminal-server") → (id, name).
fn class_of(conn: &RustConnection, window: u32) -> Option<(String, String)> {
    let reply = conn.get_property(false, window, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 256).ok()?.reply().ok()?;
    let parts: Vec<&[u8]> = reply.value.split(|&b| b == 0).filter(|p| !p.is_empty()).collect();
    let class = String::from_utf8_lossy(parts.last()?).to_string();
    if class.is_empty() || class.eq_ignore_ascii_case("coucou") {
        return None;
    }
    Some((class.to_lowercase(), super::display_name(&class)))
}

/// The app in front: (id, name). On Wayland, X11 sees only focused XWayland
/// apps (returning `None` when a native Wayland window is in front).
pub fn foreground_app() -> Option<(String, String)> {
    if std::env::var_os("DISPLAY").is_none() {
        return None;
    }
    let (conn, screen) = x11rb::connect(None).ok()?;
    let root = conn.setup().roots[screen].root;
    let active = atom(&conn, "_NET_ACTIVE_WINDOW")?;
    let reply = conn.get_property(false, root, active, AtomEnum::WINDOW, 0, 1).ok()?.reply().ok()?;
    let window = reply.value32()?.next()?;
    if window == 0 {
        return None;
    }
    class_of(&conn, window)
}

/// Apps with a window (or running desktop apps on Wayland), for "Add an app" in Styles.
pub fn running_apps() -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    if std::env::var_os("DISPLAY").is_some() {
        if let Ok((conn, screen)) = x11rb::connect(None) {
            let root = conn.setup().roots[screen].root;
            if let Some(list) = atom(&conn, "_NET_CLIENT_LIST") {
                if let Ok(Ok(reply)) = conn.get_property(false, root, list, AtomEnum::WINDOW, 0, 1024).map(|c| c.reply()) {
                    for window in reply.value32().into_iter().flatten() {
                        if let Some(app) = class_of(&conn, window) {
                            if !out.iter().any(|(id, _)| *id == app.0) {
                                out.push(app);
                            }
                        }
                    }
                }
            }
        }
    }
    if is_wayland() {
        for app in wayland_running_desktop_apps() {
            if !out.iter().any(|(id, _)| *id == app.0) {
                out.push(app);
            }
        }
    }
    out
}

/// Matches running user processes in `/proc` against installed `.desktop` entries
/// so native Wayland apps (Ptyxis, Firefox, Nautilus…) show up in Flow → Styles.
fn wayland_running_desktop_apps() -> Vec<(String, String)> {
    use std::collections::HashSet;
    use std::os::unix::fs::MetadataExt;

    let uid = unsafe { libc::getuid() };
    let mut running = HashSet::new();
    if let Ok(entries) = std::fs::read_dir("/proc") {
        for entry in entries.flatten() {
            let name = entry.file_name();
            if !name.to_string_lossy().bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            let dir = entry.path();
            if !std::fs::metadata(&dir).is_ok_and(|m| m.uid() == uid) {
                continue;
            }
            if let Ok(comm) = std::fs::read_to_string(dir.join("comm")) {
                let c = comm.trim().to_lowercase();
                if !c.is_empty() {
                    running.insert(c);
                }
            }
            if let Ok(cmdline) = std::fs::read(dir.join("cmdline")) {
                if let Some(arg0) = cmdline.split(|&b| b == 0).next().filter(|s| !s.is_empty()) {
                    let s = String::from_utf8_lossy(arg0);
                    if let Some(base) = std::path::Path::new(s.as_ref()).file_name() {
                        running.insert(base.to_string_lossy().to_lowercase());
                    }
                }
            }
        }
    }
    if running.is_empty() {
        return Vec::new();
    }

    let mut out = Vec::new();
    for dir in crate::platform::application_dirs() {
        let Ok(entries) = std::fs::read_dir(dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|x| x != "desktop") {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            if let Some(app) = match_desktop_entry(&path, &text, &running) {
                if !out.iter().any(|(id, _): &(String, String)| *id == app.0) {
                    out.push(app);
                }
            }
        }
    }
    out
}

fn match_desktop_entry(
    path: &std::path::Path,
    text: &str,
    running: &std::collections::HashSet<String>,
) -> Option<(String, String)> {
    let mut in_main = false;
    let mut name: Option<&str> = None;
    let mut exec: Option<&str> = None;
    let mut wm_class: Option<&str> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            in_main = line == "[Desktop Entry]";
            continue;
        }
        if !in_main || line.starts_with('#') {
            continue;
        }
        if line == "NoDisplay=true" || line == "Hidden=true" {
            return None;
        }
        if name.is_none() {
            if let Some(v) = line.strip_prefix("Name=") {
                name = Some(v.trim());
            }
        }
        if exec.is_none() {
            if let Some(v) = line.strip_prefix("Exec=") {
                exec = Some(v.trim());
            }
        }
        if wm_class.is_none() {
            if let Some(v) = line.strip_prefix("StartupWMClass=") {
                wm_class = Some(v.trim());
            }
        }
    }
    let label = name.filter(|s| !s.is_empty())?;
    let exec_bin = desktop_exec_basename(exec?)?;
    // comm in /proc is truncated to 15 bytes (TASK_COMM_LEN - 1).
    let short_bin: String = exec_bin.chars().take(15).collect();
    if !running.contains(&exec_bin) && !running.contains(&short_bin) {
        return None;
    }
    let stem = path.file_stem()?.to_string_lossy();
    let id_raw = wm_class.filter(|s| !s.is_empty()).unwrap_or(&stem);
    if id_raw.eq_ignore_ascii_case("coucou") || exec_bin == "coucou" {
        return None;
    }
    Some((id_raw.to_lowercase(), label.to_string()))
}

fn desktop_exec_basename(exec: &str) -> Option<String> {
    for token in exec.split_whitespace() {
        let clean = token.trim_matches('"').trim_matches('\'');
        if clean.is_empty() || clean == "env" || clean.contains('=') || clean.starts_with('-') {
            continue;
        }
        let base = std::path::Path::new(clean).file_name()?.to_string_lossy().to_lowercase();
        // Skip wrapper launchers whose comm is the wrapper rather than the app.
        if matches!(base.as_str(), "sh" | "bash" | "flatpak" | "snap" | "xdg-open") {
            continue;
        }
        return Some(base);
    }
    None
}

/// Terminals paste with Ctrl+Shift+V.
pub fn is_terminal(id: &str) -> bool {
    matches!(
        id,
        "gnome-terminal-server" | "gnome-terminal" | "kgx" | "org.gnome.console" | "ptyxis" | "konsole" | "kitty"
            | "alacritty" | "xterm" | "uxterm" | "terminator" | "tilix" | "org.wezfurlong.wezterm" | "wezterm"
            | "foot" | "xfce4-terminal" | "mate-terminal" | "lxterminal" | "qterminal" | "blackbox"
            | "com.raggesilver.blackbox" | "ghostty" | "com.mitchellh.ghostty" | "warp" | "terminal"
    )
}
