//! Files and images attached to a message, the way pi's terminal UI does it:
//! the message carries a path and the model reads the file with its tools.
//!
//! - A pasted image is written to `$TMPDIR/pi-clipboard-<id>.<ext>`, exactly
//!   where pi's terminal UI puts it.
//! - A pasted or dropped file gets a temporary link,
//!   `$TMPDIR/pi-gpui-attachments/<id>/<name>`, so the path in the message is
//!   short and stable while the original stays where it is. Windows cannot
//!   make symlinks without extra privileges, so there the file is copied.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const IMAGE_EXTENSIONS: [&str; 7] = ["png", "jpg", "jpeg", "gif", "webp", "bmp", "tiff"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentKind {
    Image,
    File,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Attachment {
    /// Shown in the message field as `[label]`; unique within the field.
    pub label: String,
    /// What the message sends.
    pub path: PathBuf,
    pub kind: AttachmentKind,
}

impl Attachment {
    pub fn token(&self) -> String {
        format!("[{}]", self.label)
    }
}

pub fn is_image(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            IMAGE_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())
        })
}

/// SVGs preview as pictures, but they stay files in messages, not images.
pub fn is_svg(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("svg"))
}

/// A temporary link to `original`, keeping its file name.
pub fn link_file(original: &Path) -> std::io::Result<PathBuf> {
    let name = original
        .file_name()
        .ok_or_else(|| std::io::Error::other("the path has no file name"))?;
    let directory = std::env::temp_dir()
        .join("pi-gpui-attachments")
        .join(unique_id());
    std::fs::create_dir_all(&directory)?;
    let link = directory.join(name);
    #[cfg(unix)]
    std::os::unix::fs::symlink(original, &link)?;
    #[cfg(target_os = "windows")]
    {
        let linked = if original.is_dir() {
            std::os::windows::fs::symlink_dir(original, &link)
        } else {
            std::os::windows::fs::symlink_file(original, &link)
        };
        if linked.is_err() {
            // Developer mode is off: copy instead, so the message still works.
            copy_path(original, &link)?;
        }
    }
    Ok(link)
}

#[cfg(target_os = "windows")]
fn copy_path(original: &Path, destination: &Path) -> std::io::Result<()> {
    if original.is_dir() {
        std::fs::create_dir_all(destination)?;
        for entry in std::fs::read_dir(original)? {
            let entry = entry?;
            copy_path(&entry.path(), &destination.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        std::fs::copy(original, destination).map(drop)
    }
}

/// Writes a clipboard image where pi's terminal UI writes it. TIFF and BMP
/// (what macOS screenshots often put on the clipboard) become PNG, which
/// every model and pi's `read` tool understand.
pub fn save_clipboard_image(image: &gpui::Image) -> std::io::Result<PathBuf> {
    use gpui::ImageFormat;
    let extension = match image.format {
        ImageFormat::Png | ImageFormat::Tiff | ImageFormat::Bmp => "png",
        ImageFormat::Jpeg => "jpg",
        ImageFormat::Webp => "webp",
        ImageFormat::Gif => "gif",
        ImageFormat::Svg => "svg",
    };
    let path = std::env::temp_dir().join(format!("pi-clipboard-{}.{extension}", unique_id()));
    match image.format {
        ImageFormat::Tiff | ImageFormat::Bmp => {
            let format = if image.format == ImageFormat::Tiff {
                image::ImageFormat::Tiff
            } else {
                image::ImageFormat::Bmp
            };
            let decoded = image::load_from_memory_with_format(&image.bytes, format)
                .map_err(|error| std::io::Error::other(error.to_string()))?;
            let file = std::fs::File::create(&path)?;
            decoded
                .write_to(&mut std::io::BufWriter::new(file), image::ImageFormat::Png)
                .map_err(|error| std::io::Error::other(error.to_string()))?;
        }
        _ => std::fs::write(&path, &image.bytes)?,
    }
    Ok(path)
}

/// Bigger files are better copied by hand than kept in a message.
const MAX_UPLOAD_BYTES: u64 = 100 * 1024 * 1024;

/// Copies an attachment to another machine and returns its path there, which
/// is what the message for pi says. Blocking.
pub fn upload(host: &str, path: &Path) -> Result<String, String> {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let failed = |error: String| {
        t!(
            "remote-upload-failed",
            file = name,
            host = host,
            error = error
        )
    };
    let metadata = std::fs::metadata(path).map_err(|error| failed(error.to_string()))?;
    if metadata.is_dir() {
        return Err(t!("remote-upload-folder", file = name));
    }
    if metadata.len() > MAX_UPLOAD_BYTES {
        return Err(t!("remote-upload-too-big", file = name));
    }
    let contents = std::fs::read(path).map_err(|error| failed(error.to_string()))?;
    crate::machine::get(host)
        .upload(&name, &contents)
        .map_err(|error| failed(error.to_string()))
}

/// Absolute paths of existing image files mentioned in `text`, in order.
/// Paths may contain spaces, so every path start (`/`, and `C:\` or `C:/` on
/// Windows) that begins a word is tried against every image extension after it.
pub fn image_paths_in(text: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut search_from = 0;
    while let Some(start) = next_path_start(text, search_from) {
        search_from = start + 1;
        let rest = &text[start..];
        let mut best = None;
        for (index, _) in rest.match_indices('.') {
            let tail = &rest[index + 1..];
            let Some(extension) = IMAGE_EXTENSIONS
                .iter()
                .find(|extension| tail.to_ascii_lowercase().starts_with(*extension))
            else {
                continue;
            };
            let end = index + 1 + extension.len();
            let ends_word = rest[end..]
                .chars()
                .next()
                .is_none_or(|character| character.is_whitespace() || "\"').,`".contains(character));
            if ends_word && Path::new(&rest[..end]).is_file() {
                best = Some(end);
            }
            if rest[..index].contains('\n') {
                break;
            }
        }
        if let Some(end) = best {
            let path = PathBuf::from(&rest[..end]);
            if !found.contains(&path) {
                found.push(path);
            }
            search_from = start + end;
        }
    }
    found
}

/// The next index where an absolute path starts a word: `/…` anywhere, and
/// `C:\…` or `C:/…` on Windows.
fn next_path_start(text: &str, from: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    // `from` is 0 or just past an ASCII character, so it is a char boundary.
    let mut previous = text[..from].chars().next_back();
    for (offset, character) in text[from..].char_indices() {
        let index = from + offset;
        let starts_word =
            previous.is_none_or(|previous| previous.is_whitespace() || "\"'(`".contains(previous));
        previous = Some(character);
        if !starts_word {
            continue;
        }
        if character == '/' {
            return Some(index);
        }
        if character.is_ascii_alphabetic()
            && bytes.get(index + 1) == Some(&b':')
            && matches!(bytes.get(index + 2), Some(b'\\' | b'/'))
        {
            return Some(index);
        }
    }
    None
}

fn unique_id() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    format!(
        "{:x}-{:x}-{:x}",
        nanos,
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uploads_show_their_name() {
        assert_eq!(
            display_text("look at /home/me/.pi-gpui/uploads/19a-1f-0/a b.png please"),
            "look at a b.png please"
        );
        let other = "ls /home/me/.pi-gpui/uploads/ and /x/.pi-gpui/uploads/no id/a";
        assert_eq!(display_text(other), other);
    }

    #[test]
    fn text_in_any_language_is_searched_for_paths() {
        // Every character here but the path is longer than one byte.
        assert!(image_paths_in("привет, посмотри 你好 🙂").is_empty());
        let image = std::env::temp_dir().join(format!("pi-gpui-{}.png", unique_id()));
        std::fs::write(&image, "x").unwrap();
        let text = format!("посмотри {} — вот", image.display());
        assert_eq!(image_paths_in(&text), vec![image.clone()]);
        let _ = std::fs::remove_file(&image);
    }

    /// A screenshot copied on a Mac arrives as TIFF.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_tiff_from_the_clipboard_is_saved_as_png() {
        let tiff = std::env::temp_dir().join(format!("pi-gpui-{}.tiff", unique_id()));
        let converted = std::process::Command::new("sips")
            .args([
                "-s",
                "format",
                "tiff",
                "resources/linux/pi-gpui.png",
                "--out",
            ])
            .arg(&tiff)
            .output()
            .unwrap();
        assert!(converted.status.success());
        let image = gpui::Image::from_bytes(gpui::ImageFormat::Tiff, std::fs::read(&tiff).unwrap());
        let saved = save_clipboard_image(&image).unwrap();
        assert_eq!(saved.extension().and_then(|e| e.to_str()), Some("png"));
        let decoded = image::open(&saved).unwrap();
        assert!(decoded.width() > 0 && decoded.height() > 0);
        let _ = std::fs::remove_file(&tiff);
        let _ = std::fs::remove_file(&saved);
    }

    #[test]
    fn links_keep_the_file_name_and_point_at_the_original() {
        let original = std::env::temp_dir().join(format!("pi-gpui-original-{}.txt", unique_id()));
        std::fs::write(&original, "hello").unwrap();
        let link = link_file(&original).unwrap();
        assert_eq!(link.file_name(), original.file_name());
        assert_eq!(std::fs::read_to_string(&link).unwrap(), "hello");
        let _ = std::fs::remove_file(&original);
        let _ = std::fs::remove_dir_all(link.parent().unwrap());
    }

    #[test]
    fn finds_existing_image_paths_even_with_spaces() {
        let directory = std::env::temp_dir().join(format!("pi gpui images {}", unique_id()));
        std::fs::create_dir_all(&directory).unwrap();
        let image = directory.join("screen shot.png");
        std::fs::write(&image, b"png").unwrap();
        let text = format!("look at {} and /nope/missing.png, thanks", image.display());
        assert_eq!(image_paths_in(&text), vec![image.clone()]);
        assert!(is_image(&image));
        assert!(!is_image(Path::new("/tmp/notes.txt")));
        assert!(is_svg(Path::new("/tmp/icon.SVG")));
        assert!(!is_image(Path::new("/tmp/icon.svg")));
        assert!(!is_svg(Path::new("/tmp/notes.txt")));
        let pasted = std::env::temp_dir().join("pi-clipboard-abc.png");
        assert_eq!(
            display_text(&format!("see {} now", pasted.display())),
            "see [Image] now"
        );
        let _ = std::fs::remove_dir_all(&directory);
    }
}

/// `/home/me/.pi-gpui/uploads/<id>/a.png` as its name: an attachment of a
/// session on another machine.
fn shorten_uploads(text: &str) -> String {
    const MARKER: &str = "/.pi-gpui/uploads/";
    let mut shown = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(position) = rest.find(MARKER) {
        // Back to where the path starts.
        let start = rest[..position]
            .rfind(char::is_whitespace)
            .map_or(0, |space| space + 1);
        let after = &rest[position + MARKER.len()..];
        let Some((id, _)) = after.split_once('/').filter(|(id, _)| {
            !id.is_empty() && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
        }) else {
            shown.push_str(&rest[..position + MARKER.len()]);
            rest = after;
            continue;
        };
        shown.push_str(&rest[..start]);
        rest = &after[id.len() + 1..];
    }
    shown.push_str(rest);
    shown
}

/// An image shown in the transcript: a file on disk, or bytes that came
/// inline with a message (base64 image blocks).
#[derive(Clone)]
pub enum Picture {
    File(PathBuf),
    Data(std::sync::Arc<gpui::Image>),
}

impl Picture {
    pub fn source(&self) -> gpui::ImageSource {
        match self {
            Picture::File(path) => path.clone().into(),
            Picture::Data(image) => image.clone().into(),
        }
    }

    /// Image blocks of a message or tool result:
    /// `{"type": "image", "data": "<base64>", "mimeType": "image/png"}`.
    pub fn from_content(content: &serde_json::Value) -> Vec<Picture> {
        use base64::Engine as _;
        content
            .as_array()
            .into_iter()
            .flatten()
            .filter(|block| block["type"] == "image")
            .filter_map(|block| {
                let format = gpui::ImageFormat::from_mime_type(block["mimeType"].as_str()?)?;
                let bytes = base64::engine::general_purpose::STANDARD
                    .decode(block["data"].as_str()?)
                    .ok()?;
                Some(Picture::Data(std::sync::Arc::new(gpui::Image::from_bytes(
                    format, bytes,
                ))))
            })
            .collect()
    }

    /// Pictures of a user message: inline image blocks, then image files
    /// whose paths appear in its text.
    pub fn of_message(content: &serde_json::Value, text: &str) -> Vec<Picture> {
        let mut pictures = Self::from_content(content);
        pictures.extend(image_paths_in(text).into_iter().map(Picture::File));
        pictures
    }
}

/// Text for display: paths of attachments this app (or pi's terminal UI)
/// created in the temp folder become `[Image]` or `[file name]`, as they
/// looked in the message field. The message itself keeps the real paths.
pub fn display_text(text: &str) -> String {
    let text = shorten_uploads(text);
    let text = text.as_str();
    let temp = std::env::temp_dir();
    let temp = temp.to_string_lossy();
    let temp = temp.trim_end_matches('/');
    if !text.contains(temp) {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(position) = rest.find(temp) {
        out.push_str(&rest[..position]);
        let after = &rest[position + temp.len()..];
        let after = after.strip_prefix('/').unwrap_or(after);
        let replaced = if after.starts_with("pi-clipboard-") {
            let end = after.find(char::is_whitespace).unwrap_or(after.len());
            Some(("[Image]".to_string(), end))
        } else if let Some(tail) = after.strip_prefix("pi-gpui-attachments/") {
            tail.split_once('/').and_then(|(id, name_and_rest)| {
                let directory = std::env::temp_dir().join("pi-gpui-attachments").join(id);
                let name = std::fs::read_dir(directory)
                    .ok()?
                    .flatten()
                    .next()?
                    .file_name()
                    .to_string_lossy()
                    .into_owned();
                name_and_rest.starts_with(&name).then(|| {
                    let consumed = "pi-gpui-attachments/".len() + id.len() + 1 + name.len();
                    (format!("[{name}]"), consumed)
                })
            })
        } else {
            None
        };
        match replaced {
            Some((label, consumed)) => {
                out.push_str(&label);
                rest = &after[consumed..];
            }
            None => {
                out.push_str(&rest[position..position + temp.len()]);
                rest = &rest[position + temp.len()..];
            }
        }
    }
    out.push_str(rest);
    out
}
