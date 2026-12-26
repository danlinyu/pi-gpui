//! Platform pieces gpui 0.2.2 does not provide: AppKit calls on macOS, the
//! freedesktop equivalents on Linux, and Win32 calls on Windows.

// `objc` 0.2 macros probe a `cargo-clippy` feature that modern rustc flags.
#![allow(unexpected_cfgs)]

use gpui::Window;

/// Starts dragging the window from our custom title bar.
///
/// Call it on the first mouse move after a mouse down in the title bar, like
/// Zed does. Newer gpui implements this in `Window::start_window_move` with
/// `-[NSWindow performWindowDragWithEvent:]`; in 0.2.2 that method is a no-op
/// on macOS, so we send the same message ourselves.
#[cfg(target_os = "macos")]
pub fn start_window_drag(window: &Window) {
    use objc::runtime::Object;
    use objc::{class, msg_send, sel, sel_impl};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    // `Window` also has an inherent `window_handle()`; ask the raw-window-handle trait.
    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        return;
    };
    let view = appkit.ns_view.as_ptr() as *mut Object;

    // SAFETY: `view` is gpui's live NSView for this window (we are inside one of
    // its event handlers, on the main thread). All messages are standard AppKit
    // API, and null results are checked before use.
    unsafe {
        let ns_window: *mut Object = msg_send![view, window];
        if ns_window.is_null() {
            return;
        }
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let event: *mut Object = msg_send![app, currentEvent];
        if event.is_null() {
            return;
        }
        let _: () = msg_send![ns_window, performWindowDragWithEvent: event];
    }
}

/// Linux: ask the compositor to move the window.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn start_window_drag(window: &Window) {
    window.start_window_move();
}

/// Windows: nothing to start. The title bar is a drag area for gpui's hit
/// test (`WindowControlArea::Drag`), so the system moves the window itself,
/// as it does for a native title bar.
#[cfg(target_os = "windows")]
pub fn start_window_drag(_window: &Window) {}

/// Tells macOS whether the app looks dark or light, so system-drawn parts
/// (traffic lights, menus, scroll bars, permission sheets) and other apps
/// asking for our appearance match the theme instead of the system setting.
#[cfg(target_os = "macos")]
pub fn set_app_appearance(dark: bool) {
    use std::ffi::CString;

    use objc::runtime::Object;
    use objc::{class, msg_send, sel, sel_impl};

    let name = if dark {
        "NSAppearanceNameDarkAqua"
    } else {
        "NSAppearanceNameAqua"
    };
    let Ok(name) = CString::new(name) else {
        return;
    };
    // SAFETY: called on the main thread after AppKit finished launching; all
    // messages are standard AppKit API and null results are checked.
    unsafe {
        let name: *mut Object = msg_send![class!(NSString), stringWithUTF8String: name.as_ptr()];
        let appearance: *mut Object = msg_send![class!(NSAppearance), appearanceNamed: name];
        if appearance.is_null() {
            return;
        }
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let _: () = msg_send![app, setAppearance: appearance];
    }
}

#[cfg(not(target_os = "macos"))]
pub fn set_app_appearance(_dark: bool) {}

/// Moves a file to the Trash, so a deleted session can still be restored.
#[cfg(target_os = "macos")]
pub fn move_to_trash(path: &std::path::Path) -> Result<(), String> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt as _;

    use objc::runtime::{NO, Object};
    use objc::{class, msg_send, sel, sel_impl};

    let path_c = CString::new(path.as_os_str().as_bytes()).map_err(|error| error.to_string())?;
    // SAFETY: standard Foundation calls on the main thread; the out-pointers
    // are valid for the duration of the call and results are checked.
    unsafe {
        let string: *mut Object =
            msg_send![class!(NSString), stringWithUTF8String: path_c.as_ptr()];
        let url: *mut Object = msg_send![class!(NSURL), fileURLWithPath: string];
        let manager: *mut Object = msg_send![class!(NSFileManager), defaultManager];
        let mut error: *mut Object = std::ptr::null_mut();
        let ok: objc::runtime::BOOL = msg_send![
            manager,
            trashItemAtURL: url
            resultingItemURL: std::ptr::null_mut::<*mut Object>()
            error: &mut error
        ];
        if ok != NO {
            return Ok(());
        }
        if error.is_null() {
            return Err(t!("trash-failed"));
        }
        let description: *mut Object = msg_send![error, localizedDescription];
        let utf8: *const std::os::raw::c_char = msg_send![description, UTF8String];
        Err(std::ffi::CStr::from_ptr(utf8)
            .to_string_lossy()
            .into_owned())
    }
}

/// Windows: the Recycle Bin, through the .NET API that knows about it.
#[cfg(target_os = "windows")]
pub fn move_to_trash(path: &std::path::Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt as _;
    use std::process::Command;

    // delete_file wants single quotes; PowerShell escapes them by doubling.
    let escaped = path.display().to_string().replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName Microsoft.VisualBasic; \
         [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteFile('{escaped}', \
         'OnlyErrorDialogs', 'SendToRecycleBin')"
    );
    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(if message.is_empty() {
            t!("trash-failed-recycle-bin")
        } else {
            message
        })
    }
}

/// `gio trash` (GLib, on GNOME and most other desktops), then `kioclient`
/// (KDE), then `trash-put` (trash-cli). Never deletes for good: without any of
/// them the file stays where it is.
#[cfg(all(unix, not(target_os = "macos")))]
pub fn move_to_trash(path: &std::path::Path) -> Result<(), String> {
    use std::process::Command;

    let attempts: [(&str, &[&str]); 3] = [
        ("gio", &["trash", "--"]),
        ("kioclient", &["move"]),
        ("trash-put", &["--"]),
    ];
    for (program, args) in attempts {
        let mut command = Command::new(program);
        command.args(args).arg(path);
        if program == "kioclient" {
            command.arg("trash:/");
        }
        match command.output() {
            Ok(output) if output.status.success() => return Ok(()),
            Ok(output) => {
                let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
                return Err(if message.is_empty() {
                    t!("trash-failed")
                } else {
                    message
                });
            }
            Err(_) => continue,
        }
    }
    Err(t!("trash-no-tool"))
}

/// Shows the file in Finder, Explorer or the Linux file manager.
pub fn reveal_in_file_manager(path: &std::path::Path) {
    use std::process::Command;

    let result = if cfg!(target_os = "macos") {
        Command::new("open").arg("-R").arg(path).spawn().map(drop)
    } else if cfg!(target_os = "windows") {
        // `/select,<path>` opens the folder with the file selected; Explorer
        // treats a folder as "open it".
        Command::new("explorer")
            .arg(format!("/select,{}", path.display()))
            .spawn()
            .map(drop)
    } else {
        // The freedesktop FileManager1 interface selects the file (Nautilus,
        // Dolphin, Nemo, Thunar…); otherwise just open its folder.
        let uri = file_uri(path);
        let selected = Command::new("gdbus")
            .args([
                "call",
                "--session",
                "--dest",
                "org.freedesktop.FileManager1",
                "--object-path",
                "/org/freedesktop/FileManager1",
                "--method",
                "org.freedesktop.FileManager1.ShowItems",
            ])
            .arg(format!("['{}']", uri.replace('\'', "%27")))
            .arg("")
            .output()
            .is_ok_and(|output| output.status.success());
        if selected {
            Ok(())
        } else {
            let folder = path.parent().unwrap_or(path);
            Command::new("xdg-open").arg(folder).spawn().map(drop)
        }
    };
    if let Err(error) = result {
        eprintln!("pi-gpui: could not reveal {}: {error}", path.display());
    }
}

/// Opens a file in Zed, Cursor, or VS Code (jumping to `line` when supported),
/// otherwise falls back to the system default editor.
pub fn open_in_editor(path: &std::path::Path) {
    open_in_editor_at(path, None);
}

/// Opens a file in an installed desktop editor, jumping directly to 1-based `line` when possible.
pub fn open_in_editor_at(path: &std::path::Path, line: Option<u32>) {
    use std::process::Command;

    // Zed opens files over ssh by itself; other editors get no path that
    // means nothing on this computer.
    if let Some((host, there)) = crate::remote_path::split(path) {
        let mut link = format!("zed://ssh/{host}");
        push_percent_encoded(&mut link, there.to_string_lossy().as_bytes(), b"/-._~");
        if let Some(line) = line {
            link.push_str(&format!(":{line}"));
        }
        if let Err(error) = open_link(&link) {
            eprintln!("pi-gpui: could not open {link}: {error}");
        }
        return;
    }

    let path_with_line = line.map(|l| format!("{}:{l}", path.display()));
    let result = if cfg!(target_os = "macos") {
        if let Some(zed) = crate::pi::find_on_path("zed") {
            let mut command = Command::new(zed);
            if let Some(target) = &path_with_line {
                command.arg(target);
            } else {
                command.arg(path);
            }
            command.spawn().map(drop)
        } else if let Some(cli) = ["cursor", "code"]
            .into_iter()
            .find_map(crate::pi::find_on_path)
        {
            let mut command = Command::new(cli);
            if let Some(target) = &path_with_line {
                command.arg("--goto").arg(target);
            } else {
                command.arg(path);
            }
            command.spawn().map(drop)
        } else {
            let zed = std::path::Path::new("/Applications/Zed.app");
            let mut command = Command::new("open");
            if zed.exists() {
                command.arg("-a").arg(zed);
            } else {
                command.arg("-t");
            }
            command.arg(path).spawn().map(drop)
        }
    } else if cfg!(target_os = "windows") {
        if let Some(zed) = crate::pi::find_on_path("zed") {
            let mut command = Command::new(zed);
            if let Some(target) = &path_with_line {
                command.arg(target);
            } else {
                command.arg(path);
            }
            command.spawn().map(drop)
        } else if let Some(cli) = ["cursor", "code"]
            .into_iter()
            .find_map(crate::pi::find_on_path)
        {
            let mut command = Command::new(cli);
            if let Some(target) = &path_with_line {
                command.arg("--goto").arg(target);
            } else {
                command.arg(path);
            }
            hide_console(&mut command);
            command.spawn().map(drop)
        } else {
            // `start` (a cmd built-in) opens the file with its associated app.
            let mut command = Command::new("cmd");
            command.args(["/C", "start", ""]).arg(path);
            hide_console(&mut command);
            command.spawn().map(drop)
        }
    } else if let Some(zed) = ["zed", "zeditor"]
        .into_iter()
        .find_map(crate::pi::find_on_path)
    {
        let mut command = Command::new(zed);
        if let Some(target) = &path_with_line {
            command.arg(target);
        } else {
            command.arg(path);
        }
        command.spawn().map(drop)
    } else if let Some(cli) = ["cursor", "code"]
        .into_iter()
        .find_map(crate::pi::find_on_path)
    {
        let mut command = Command::new(cli);
        if let Some(target) = &path_with_line {
            command.arg("--goto").arg(target);
        } else {
            command.arg(path);
        }
        command.spawn().map(drop)
    } else {
        Command::new("xdg-open").arg(path).spawn().map(drop)
    };
    if let Err(error) = result {
        eprintln!("pi-gpui: could not open {}: {error}", path.display());
    }
}

/// Hands a link to the program registered for it.
fn open_link(link: &str) -> std::io::Result<()> {
    use std::process::Command;

    let mut command = if cfg!(target_os = "macos") {
        Command::new("open")
    } else if cfg!(target_os = "windows") {
        let mut command = Command::new("cmd");
        command.args(["/C", "start", ""]);
        hide_console(&mut command);
        command
    } else {
        Command::new("xdg-open")
    };
    command.arg(link).spawn().map(drop)
}

/// `file://` URI with the bytes that need it percent-encoded.
#[cfg(not(target_os = "windows"))]
fn file_uri(path: &std::path::Path) -> String {
    use std::os::unix::ffi::OsStrExt as _;

    let mut uri = String::from("file://");
    push_percent_encoded(&mut uri, path.as_os_str().as_bytes(), b"/-._~");
    uri
}

/// `C:\Users\me\my app` → `file:///C:/Users/me/my%20app`.
#[cfg(target_os = "windows")]
fn file_uri(path: &std::path::Path) -> String {
    let text = path.to_string_lossy();
    // `canonicalize` returns `\\?\C:\…`; the prefix is not part of the path.
    let text = text.strip_prefix(r"\\?\").unwrap_or(&text);
    let text = text.replace('\\', "/");
    if let Some(unc) = text.strip_prefix("//") {
        // `\\server\share\file` → `file://server/share/file`.
        let mut uri = String::from("file://");
        push_percent_encoded(&mut uri, unc.as_bytes(), b"/-._~");
        uri
    } else {
        let mut uri = String::from("file:///");
        push_percent_encoded(&mut uri, text.trim_start_matches('/').as_bytes(), b"/-._~:");
        uri
    }
}

fn push_percent_encoded(uri: &mut String, bytes: &[u8], safe: &[u8]) {
    for &byte in bytes {
        if byte.is_ascii_alphanumeric() || safe.contains(&byte) {
            uri.push(byte as char);
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
}

/// Puts text on the clipboard. On Wayland gpui 0.2.2 sets the selection with
/// the last key press serial, which wlroots rejects after a mouse click, so
/// `wl-copy` takes the text when it is installed. It runs off the UI thread;
/// when it is missing or fails, the text goes to the gpui clipboard after all.
pub fn write_clipboard(cx: &mut gpui::App, text: String) {
    #[cfg(all(unix, not(target_os = "macos")))]
    if should_use_wl_copy(std::env::var_os("WAYLAND_DISPLAY").as_deref()) {
        cx.spawn(async move |cx| {
            let (copied, text) = cx
                .background_executor()
                .spawn(async move { (wl_copy(&text), text) })
                .await;
            if !copied {
                cx.update(|cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string(text)))
                    .ok();
            }
        })
        .detach();
        return;
    }
    cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
}

/// Files copied in Finder (file URLs on the general pasteboard).
#[cfg(target_os = "macos")]
pub fn clipboard_file_paths() -> Vec<std::path::PathBuf> {
    use std::ffi::{CStr, CString};

    use objc::runtime::{Class, Object, YES};
    use objc::{class, msg_send, sel, sel_impl};

    let Ok(key) = CString::new("NSPasteboardURLReadingFileURLsOnlyKey") else {
        return Vec::new();
    };
    let mut paths = Vec::new();
    // SAFETY: standard AppKit/Foundation calls on the main thread; every
    // returned object is checked for null before use.
    unsafe {
        let pasteboard: *mut Object = msg_send![class!(NSPasteboard), generalPasteboard];
        if pasteboard.is_null() {
            return paths;
        }
        let url_class: *const Class = class!(NSURL);
        let classes: *mut Object = msg_send![class!(NSArray), arrayWithObject: url_class];
        let key: *mut Object = msg_send![class!(NSString), stringWithUTF8String: key.as_ptr()];
        let yes: *mut Object = msg_send![class!(NSNumber), numberWithBool: YES];
        let options: *mut Object =
            msg_send![class!(NSDictionary), dictionaryWithObject: yes forKey: key];
        let urls: *mut Object =
            msg_send![pasteboard, readObjectsForClasses: classes options: options];
        if urls.is_null() {
            return paths;
        }
        let count: usize = msg_send![urls, count];
        for index in 0..count {
            let url: *mut Object = msg_send![urls, objectAtIndex: index];
            let path: *mut Object = msg_send![url, path];
            if path.is_null() {
                continue;
            }
            let utf8: *const std::os::raw::c_char = msg_send![path, UTF8String];
            if !utf8.is_null() {
                paths.push(std::path::PathBuf::from(
                    CStr::from_ptr(utf8).to_string_lossy().into_owned(),
                ));
            }
        }
    }
    paths
}

/// Files copied in Explorer (a `CF_HDROP` on the clipboard).
#[cfg(target_os = "windows")]
pub fn clipboard_file_paths() -> Vec<std::path::PathBuf> {
    use windows::Win32::System::DataExchange::{
        CloseClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
    };
    use windows::Win32::System::Ole::CF_HDROP;
    use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};

    // `DragQueryFileW` asks for the count with this index.
    const FILES_COUNT: u32 = 0xFFFF_FFFF;
    let mut paths = Vec::new();
    // SAFETY: standard clipboard API. The clipboard is closed on every path,
    // and the returned handles are only read while it stays open.
    unsafe {
        if OpenClipboard(None).is_err() {
            return paths;
        }
        if IsClipboardFormatAvailable(CF_HDROP.0 as u32).is_ok()
            && let Ok(data) = GetClipboardData(CF_HDROP.0 as u32)
        {
            let hdrop = HDROP(data.0);
            for index in 0..DragQueryFileW(hdrop, FILES_COUNT, None) {
                let length = DragQueryFileW(hdrop, index, None) as usize;
                let mut buffer = vec![0u16; length + 1];
                if DragQueryFileW(hdrop, index, Some(&mut buffer)) == 0 {
                    continue;
                }
                buffer.truncate(length);
                paths.push(std::path::PathBuf::from(String::from_utf16_lossy(&buffer)));
            }
        }
        let _ = CloseClipboard();
    }
    paths
}

/// Files copied in a Linux file manager (`text/uri-list` on the clipboard).
/// Needs `wl-paste` on Wayland or `xclip` on X11.
#[cfg(all(unix, not(target_os = "macos")))]
pub fn clipboard_file_paths() -> Vec<std::path::PathBuf> {
    use std::time::Duration;

    let attempts: [(&str, &str, &[&str]); 2] = [
        ("WAYLAND_DISPLAY", "wl-paste", &["--type", "text/uri-list"]),
        (
            "DISPLAY",
            "xclip",
            &["-selection", "clipboard", "-t", "text/uri-list", "-o"],
        ),
    ];
    for (display_var, program, args) in attempts {
        if std::env::var_os(display_var).is_none_or(|value| value.is_empty()) {
            continue;
        }
        let Some(bytes) = command_stdout(program, args, Duration::from_millis(500)) else {
            continue;
        };
        let paths: Vec<std::path::PathBuf> = parse_uri_list(&bytes)
            .into_iter()
            .filter(|path| std::fs::symlink_metadata(path).is_ok())
            .collect();
        if !paths.is_empty() {
            return paths;
        }
    }
    Vec::new()
}

/// Wayland only; false elsewhere so the gpui clipboard is used.
#[cfg(all(unix, not(target_os = "macos")))]
fn should_use_wl_copy(wayland_display: Option<&std::ffi::OsStr>) -> bool {
    wayland_display.is_some_and(|display| !display.is_empty())
}

/// Copies through `wl-copy` (from `wl-clipboard`) without a shell. Blocks for
/// up to a second, so it runs on a background thread. A missing, failing or
/// stuck tool returns false so the caller falls back to gpui. The type is
/// given because `wl-copy` otherwise guesses it from the content and offers
/// text starting with `%PDF-` only as `application/pdf`.
#[cfg(all(unix, not(target_os = "macos")))]
fn wl_copy(text: &str) -> bool {
    use std::io::Write as _;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    const TIMEOUT: Duration = Duration::from_millis(1000);

    let Ok(mut child) = Command::new("wl-copy")
        .args(["--type", "text/plain;charset=utf-8"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    let Some(mut stdin) = child.stdin.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return false;
    };
    std::thread::scope(|scope| {
        let writer = scope.spawn(move || {
            let written = stdin.write_all(text.as_bytes()).is_ok();
            drop(stdin);
            written
        });
        let started = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    let written = writer.join().unwrap_or(false);
                    return written && status.success();
                }
                Ok(None) if started.elapsed() >= TIMEOUT => {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = writer.join();
                    return false;
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(10)),
                Err(_) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = writer.join();
                    return false;
                }
            }
        }
    })
}

#[cfg(all(unix, not(target_os = "macos")))]
const MAX_URI_LIST_BYTES: usize = 1024 * 1024;

/// Runs `program` with `args` and returns its stdout when it finishes within
/// `timeout` and succeeds. Output larger than `MAX_URI_LIST_BYTES` is dropped.
#[cfg(all(unix, not(target_os = "macos")))]
fn command_stdout(program: &str, args: &[&str], timeout: std::time::Duration) -> Option<Vec<u8>> {
    use std::io::Read as _;
    use std::process::{Command, Stdio};
    use std::time::Instant;

    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        // One byte past the limit tells us the list is too large to be a copy.
        stdout
            .by_ref()
            .take(MAX_URI_LIST_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
            .ok()?;
        (bytes.len() <= MAX_URI_LIST_BYTES).then_some(bytes)
    });

    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() >= timeout => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader.join();
                return None;
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(20)),
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader.join();
                return None;
            }
        }
    };
    let bytes = reader.join().ok().flatten()?;
    status.success().then_some(bytes)
}

/// The local `file://` paths in a `text/uri-list` clipboard payload, in order
/// and without duplicates. Other URLs and malformed lines are skipped.
#[cfg(all(unix, not(target_os = "macos")))]
fn parse_uri_list(bytes: &[u8]) -> Vec<std::path::PathBuf> {
    use std::collections::HashSet;
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt as _;

    let mut seen = HashSet::new();
    let mut paths = Vec::new();
    for line in bytes.split(|&byte| byte == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.is_empty() || line.starts_with(b"#") {
            continue;
        }
        let Some(decoded) = parse_file_uri(line) else {
            continue;
        };
        let path = std::path::PathBuf::from(OsString::from_vec(decoded));
        if seen.insert(path.clone()) {
            paths.push(path);
        }
    }
    paths
}

/// `file:///tmp/a%20b` → `/tmp/a b` as raw bytes. Rejects remote hosts,
/// queries, fragments and invalid percent escapes.
#[cfg(all(unix, not(target_os = "macos")))]
fn parse_file_uri(uri: &[u8]) -> Option<Vec<u8>> {
    if !uri.get(..7)?.eq_ignore_ascii_case(b"file://") {
        return None;
    }
    let rest = &uri[7..];
    let slash = rest.iter().position(|&byte| byte == b'/')?;
    let (authority, path) = rest.split_at(slash);
    if !authority.is_empty() && !authority.eq_ignore_ascii_case(b"localhost") {
        return None;
    }
    if path.contains(&b'?') || path.contains(&b'#') {
        return None;
    }

    let mut decoded = Vec::with_capacity(path.len());
    let mut index = 0;
    while index < path.len() {
        if path[index] == b'%' {
            let high = hex_value(*path.get(index + 1)?)?;
            let low = hex_value(*path.get(index + 2)?)?;
            let byte = high << 4 | low;
            // A NUL ends the path in C APIs; drop the line instead.
            if byte == 0 {
                return None;
            }
            decoded.push(byte);
            index += 3;
        } else {
            decoded.push(path[index]);
            index += 1;
        }
    }
    Some(decoded)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// A timestamp as the local clock shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalTime {
    pub year: i32,
    /// 1–12.
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

#[cfg(unix)]
pub fn local_time(ms: i64) -> LocalTime {
    let seconds = (ms / 1000) as libc::time_t;
    // SAFETY: localtime_r only writes into the struct we pass.
    let tm = unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&seconds, &mut tm);
        tm
    };
    LocalTime {
        year: 1900 + tm.tm_year,
        month: (tm.tm_mon + 1).clamp(1, 12) as u32,
        day: tm.tm_mday.clamp(1, 31) as u32,
        hour: tm.tm_hour.clamp(0, 23) as u32,
        minute: tm.tm_min.clamp(0, 59) as u32,
        second: tm.tm_sec.clamp(0, 60) as u32,
    }
}

#[cfg(target_os = "windows")]
pub fn local_time(ms: i64) -> LocalTime {
    use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};

    // FILETIME counts 100 ns ticks since 1601; Unix time counts seconds since 1970.
    const UNIX_EPOCH_TICKS: i128 = 116_444_736_000_000_000;
    let ticks = (ms.max(0) as i128 * 10_000 + UNIX_EPOCH_TICKS).min(u64::MAX as i128) as u64;
    let file_time = FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    let mut utc: SYSTEMTIME = unsafe { std::mem::zeroed() };
    let mut local: SYSTEMTIME = unsafe { std::mem::zeroed() };
    // SAFETY: both calls only write into SYSTEMTIME values we own; passing no
    // time zone means the current one, with its daylight saving rule.
    let converted = unsafe {
        FileTimeToSystemTime(&file_time, &mut utc).is_ok()
            && SystemTimeToTzSpecificLocalTime(None, &utc, &mut local).is_ok()
    };
    if !converted {
        return LocalTime {
            year: 1970,
            month: 1,
            day: 1,
            hour: 0,
            minute: 0,
            second: 0,
        };
    }
    LocalTime {
        year: local.wYear as i32,
        month: local.wMonth as u32,
        day: local.wDay as u32,
        hour: local.wHour as u32,
        minute: local.wMinute as u32,
        second: local.wSecond as u32,
    }
}

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Keeps a console window from appearing when a GUI app starts a console
/// program. On other systems there is nothing to hide.
pub fn hide_console(command: &mut std::process::Command) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt as _;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = command;
    }
}

/// Stops a child and, on Windows, the processes it started. `cmd /c pi.cmd`
/// leaves node as a grandchild, which a plain `kill` would keep running.
pub fn kill_process_tree(child: &mut std::process::Child) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;

        let mut command = Command::new("taskkill");
        command.args(["/PID", &child.id().to_string(), "/T", "/F"]);
        hide_console(&mut command);
        if command.status().is_ok_and(|status| status.success()) {
            return Ok(());
        }
    }
    child.kill()
}

/// Asks for one or more folders, or with `files` for files too, with the
/// system open panel.
///
/// gpui builds a new `NSOpenPanel` for every prompt, and building one blocks
/// the main thread while AppKit connects to its out-of-process panel service
/// (about half a second the first time, 150 ms after that). We build the panel
/// once and reuse it, so only the first prompt pays that cost.
///
/// Must not be polled while gpui is mid-update: call it from a spawned task.
#[cfg(target_os = "macos")]
pub async fn pick_paths(
    prompt: String,
    files: bool,
) -> Result<Option<Vec<std::path::PathBuf>>, String> {
    use std::cell::{Cell, RefCell};
    use std::ffi::{CStr, CString};

    use block::ConcreteBlock;
    use futures::channel::oneshot;
    use objc::runtime::{NO, Object, YES};
    use objc::{class, msg_send, sel, sel_impl};

    thread_local! {
        static PANEL: Cell<*mut Object> = const { Cell::new(std::ptr::null_mut()) };
    }
    const MODAL_RESPONSE_OK: isize = 1;

    let prompt = CString::new(prompt).map_err(|error| error.to_string())?;
    let (done_tx, done_rx) = oneshot::channel::<Option<Vec<std::path::PathBuf>>>();
    // SAFETY: runs on the main thread (gpui's foreground executor). The panel
    // is retained for the life of the app, so the pointer the completion block
    // captures stays valid; all other messages are standard AppKit API.
    unsafe {
        let mut panel = PANEL.with(Cell::get);
        if panel.is_null() {
            panel = msg_send![class!(NSOpenPanel), openPanel];
            if panel.is_null() {
                return Err("NSOpenPanel is unavailable".to_string());
            }
            let _: *mut Object = msg_send![panel, retain];
            PANEL.with(|cell| cell.set(panel));
        }
        let visible: objc::runtime::BOOL = msg_send![panel, isVisible];
        if visible != NO {
            // Already asking; bring it forward instead of starting a second prompt.
            let _: () = msg_send![panel, makeKeyAndOrderFront: std::ptr::null_mut::<Object>()];
            return Ok(None);
        }
        let _: () = msg_send![panel, setCanChooseDirectories: YES];
        let _: () = msg_send![panel, setCanChooseFiles: if files { YES } else { NO }];
        let _: () = msg_send![panel, setAllowsMultipleSelection: YES];
        let _: () = msg_send![panel, setCanCreateDirectories: YES];
        let _: () = msg_send![panel, setResolvesAliases: NO];
        let prompt: *mut Object =
            msg_send![class!(NSString), stringWithUTF8String: prompt.as_ptr()];
        let _: () = msg_send![panel, setPrompt: prompt];

        let done_tx = RefCell::new(Some(done_tx));
        let block = ConcreteBlock::new(move |response: isize| {
            let mut paths = Vec::new();
            if response == MODAL_RESPONSE_OK {
                let urls: *mut Object = msg_send![panel, URLs];
                let count: usize = if urls.is_null() {
                    0
                } else {
                    msg_send![urls, count]
                };
                for index in 0..count {
                    let url: *mut Object = msg_send![urls, objectAtIndex: index];
                    let path: *mut Object = msg_send![url, path];
                    if path.is_null() {
                        continue;
                    }
                    let utf8: *const std::os::raw::c_char = msg_send![path, UTF8String];
                    if !utf8.is_null() {
                        paths.push(std::path::PathBuf::from(
                            CStr::from_ptr(utf8).to_string_lossy().into_owned(),
                        ));
                    }
                }
            }
            if let Some(done_tx) = done_tx.borrow_mut().take() {
                let _ = done_tx.send((response == MODAL_RESPONSE_OK).then_some(paths));
            }
        });
        let block = block.copy();
        let _: () = msg_send![panel, beginWithCompletionHandler: &*block];
    }
    Ok(done_rx.await.unwrap_or(None))
}

pub use pi_gpui_host::sessions::{canonical, without_verbatim_prefix};

/// Sends a best-effort desktop notification. Call from a background thread so
/// spawning an OS notification helper never blocks the UI thread.
pub fn send_notification(title: &str, body: &str) {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let mut command = std::process::Command::new("notify-send");
        command.args(["--app-name=Pi GPUI", "--", title, body]);
        let _ = command.status();
    }
    #[cfg(target_os = "macos")]
    {
        let mut command = std::process::Command::new("osascript");
        command.args([
            "-e",
            "on run argv",
            "-e",
            "display notification (item 2 of argv) with title (item 1 of argv)",
            "-e",
            "end run",
            "--",
            title,
            body,
        ]);
        let _ = command.status();
    }
    #[cfg(target_os = "windows")]
    {
        let mut command = std::process::Command::new("powershell");
        hide_console(&mut command);
        command
            .env("PI_GPUI_NOTIFY_TITLE", title)
            .env("PI_GPUI_NOTIFY_BODY", body)
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Add-Type -AssemblyName System.Windows.Forms; \
                 $n = New-Object System.Windows.Forms.NotifyIcon; \
                 $n.Icon = [System.Drawing.SystemIcons]::Information; \
                 $n.BalloonTipTitle = $env:PI_GPUI_NOTIFY_TITLE; \
                 $n.BalloonTipText = $env:PI_GPUI_NOTIFY_BODY; \
                 $n.Visible = $true; \
                 $n.ShowBalloonTip(5000); \
                 Start-Sleep -Seconds 6; \
                 $n.Dispose()",
            ]);
        let _ = command.status();
    }
}

#[cfg(all(test, unix, not(target_os = "macos")))]
mod tests {
    use super::*;

    #[test]
    fn wl_copy_is_only_tried_on_wayland() {
        assert!(!should_use_wl_copy(None));
        assert!(!should_use_wl_copy(Some(std::ffi::OsStr::new(""))));
        assert!(should_use_wl_copy(Some(std::ffi::OsStr::new("wayland-0"))));
    }

    #[test]
    fn uri_list_keeps_local_file_paths_in_order() {
        let list = b"# a comment\r\n\r\nfile:///tmp/a%20b.txt\r\n\
                     FILE://localhost/tmp/caf%C3%A9.txt\n\
                     file:///tmp/a%20b.txt\n";
        assert_eq!(
            parse_uri_list(list),
            [
                std::path::PathBuf::from("/tmp/a b.txt"),
                std::path::PathBuf::from("/tmp/caf\u{e9}.txt"),
            ]
        );
    }

    #[test]
    fn uri_list_keeps_non_utf8_file_names() {
        use std::ffi::OsString;
        use std::os::unix::ffi::OsStringExt as _;

        assert_eq!(
            parse_uri_list(b"file:///tmp/%FF.txt\n"),
            [std::path::PathBuf::from(OsString::from_vec(
                b"/tmp/\xFF.txt".to_vec()
            ))]
        );
    }

    #[test]
    fn uri_list_dedupes_a_large_list() {
        let mut list = String::new();
        for index in (0..10_000).chain((0..10_000).rev()) {
            list.push_str(&format!("file:///tmp/{index}.txt\n"));
        }
        let paths = parse_uri_list(list.as_bytes());
        assert_eq!(paths.len(), 10_000);
        assert_eq!(paths[0], std::path::PathBuf::from("/tmp/0.txt"));
        assert_eq!(paths[9_999], std::path::PathBuf::from("/tmp/9999.txt"));
    }

    #[test]
    fn uri_list_skips_remote_malformed_and_non_file_lines() {
        let list = b"\
            file://remote/tmp/a.txt\n\
            https://example.com/a.txt\n\
            file:///tmp/%00.txt\n\
            file:///tmp/%2\n\
            file:///tmp/%GG.txt\n\
            file:///tmp/a?b.txt\n\
            file:///tmp/a#b.txt\n\
            file:relative.txt\n\
            file://\n\
            /tmp/plain.txt\n";
        assert!(parse_uri_list(list).is_empty());
    }
}
