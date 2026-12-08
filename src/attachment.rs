//! Composer file attachments: validation, MIME/kind classification, byte formatting and base64 encoding,
//! matching gasho-web's `ui/prompt-input.tsx` and `views/session.tsx`.

use std::collections::HashSet;
use std::path::Path;
use std::time::UNIX_EPOCH;

use crate::state::InputFile;
use crate::transcript_group::is_shell_input;

/// Maximum number of files that can be attached to a single message (`maxFiles` on gasho-web).
pub const MAX_FILES: usize = 5;

/// Maximum size of a single attached file in bytes (`maxFileSizeMB = 10` on gasho-web).
pub const MAX_FILE_BYTES: usize = 10 * 1024 * 1024;

/// Maximum total size of all files attached to a single message (`MAX_FILES_BYTES` on gasho-web).
pub const MAX_TOTAL_BYTES: usize = 10 * 1024 * 1024;

/// File category used to choose an icon on attachment preview chips.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Image,
    Pdf,
    Code,
    Data,
    Archive,
    File,
}

impl FileKind {
    /// Icon asset name in `ui::icons`.
    pub fn icon_name(self) -> &'static str {
        match self {
            FileKind::Image => "image",
            FileKind::Pdf => "file-text",
            FileKind::Code => "file-code",
            FileKind::Data => "table",
            FileKind::Archive => "file-archive",
            FileKind::File => "file-text",
        }
    }
}

/// Key used to skip re-attaching the exact same file from disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DedupKey {
    pub name: String,
    pub size: usize,
    pub modified_ms: Option<u128>,
}

/// A file queued in the composer before being sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedFile {
    pub id: u64,
    pub name: String,
    pub size: usize,
    pub mime: Option<String>,
    pub dedup: Option<DedupKey>,
    pub bytes: Vec<u8>,
}

/// Raw file read from disk or clipboard before validation and insertion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingFile {
    pub name: String,
    pub mime: Option<String>,
    pub dedup: Option<DedupKey>,
    pub bytes: Vec<u8>,
}

/// Result of validating and adding one or more files to a queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddOutcome {
    pub added_ids: Vec<u64>,
    pub error: Option<String>,
}

/// Attachment list held by the composer (and preserved across session switches in drafts).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AttachmentQueue {
    items: Vec<QueuedFile>,
    next_id: u64,
}

impl AttachmentQueue {
    pub fn items(&self) -> &[QueuedFile] {
        &self.items
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn total_bytes(&self) -> usize {
        self.items.iter().map(|f| f.size).sum()
    }

    pub fn ids(&self) -> Vec<u64> {
        self.items.iter().map(|f| f.id).collect()
    }

    pub fn names(&self) -> Vec<String> {
        self.items.iter().map(|f| f.name.clone()).collect()
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }

    pub fn remove(&mut self, id: u64) -> bool {
        let before = self.items.len();
        self.items.retain(|f| f.id != id);
        self.items.len() != before
    }

    /// Removes the items whose ids match `ids` (used once a send succeeds without touching newly added files).
    pub fn remove_ids(&mut self, ids: &[u64]) {
        self.items.retain(|f| !ids.contains(&f.id));
    }

    /// Generates a non-colliding filename for a pasted clipboard image (`image.png`, `image-2.png`, ...).
    pub fn next_clipboard_name(&self, ext: &str) -> String {
        let base = format!("image.{ext}");
        if !self.items.iter().any(|f| f.name == base) {
            return base;
        }
        let mut n = 2usize;
        loop {
            let candidate = format!("image-{n}.{ext}");
            if !self.items.iter().any(|f| f.name == candidate) {
                return candidate;
            }
            n += 1;
        }
    }

    /// Validates and appends incoming files, returning inserted ids and an optional combined Japanese error notice.
    /// Already-queued errors from disk reading (`pre_errors`) are merged into the same summary.
    pub fn add_incoming(
        &mut self,
        incoming: Vec<IncomingFile>,
        pre_errors: Vec<String>,
        shell_mode: bool,
    ) -> AddOutcome {
        if shell_mode {
            return AddOutcome {
                added_ids: Vec::new(),
                error: Some("シェルのコマンドには、ファイルを添付できません。".into()),
            };
        }

        let mut problems = pre_errors;
        let mut added_ids = Vec::new();
        let max_mb = MAX_FILE_BYTES / (1024 * 1024);
        let total_mb = MAX_TOTAL_BYTES / (1024 * 1024);

        for file in incoming {
            let size = file.bytes.len();
            if size > MAX_FILE_BYTES {
                problems.push(format!("{} は {max_mb} MB を超えています", file.name));
                continue;
            }
            if let Some(ref key) = file.dedup
                && self.items.iter().any(|existing| existing.dedup.as_ref() == Some(key))
            {
                continue;
            }
            if self.items.len() >= MAX_FILES {
                problems.push(format!("添付できるファイルは {MAX_FILES} 個までです"));
                continue;
            }
            if self.total_bytes().saturating_add(size) > MAX_TOTAL_BYTES {
                problems.push(format!("添付できるのは、合わせて {total_mb} MB までです"));
                continue;
            }
            self.next_id += 1;
            let id = self.next_id;
            self.items.push(QueuedFile {
                id,
                name: file.name,
                size,
                mime: file.mime,
                dedup: file.dedup,
                bytes: file.bytes,
            });
            added_ids.push(id);
        }

        AddOutcome {
            added_ids,
            error: summarize_problems(&problems),
        }
    }

    /// Encodes all queued files into protocol `InputFile` payloads.
    pub fn to_input_files(&self) -> Vec<InputFile> {
        self.items
            .iter()
            .map(|f| InputFile {
                name: f.name.clone(),
                data: base64_encode(&f.bytes),
            })
            .collect()
    }
}

/// Deduplicates error messages in insertion order and summarizes extra count as gasho-web does.
pub fn summarize_problems(problems: &[String]) -> Option<String> {
    let mut seen = HashSet::new();
    let mut uniq = Vec::new();
    for p in problems {
        if seen.insert(p.as_str()) {
            uniq.push(p.as_str());
        }
    }
    let first = uniq.first()?;
    if uniq.len() > 1 {
        Some(format!("{first}（ほかに {} 件）", uniq.len() - 1))
    } else {
        Some((*first).to_owned())
    }
}

/// Reads a local file from disk for attachment, checking size before loading into memory.
pub fn read_local_file(path: &Path) -> Result<IncomingFile, String> {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .map(str::to_owned)
        .unwrap_or_else(|| path.display().to_string());
    let meta = std::fs::metadata(path).map_err(|e| format!("{name} を読めませんでした: {e}"))?;
    if meta.is_dir() {
        return Err(format!("{name} はフォルダーのため添付できません"));
    }
    let max_mb = MAX_FILE_BYTES / (1024 * 1024);
    if meta.len() > MAX_FILE_BYTES as u64 {
        return Err(format!("{name} は {max_mb} MB を超えています"));
    }
    let bytes = std::fs::read(path).map_err(|e| format!("{name} を読めませんでした: {e}"))?;
    if bytes.len() > MAX_FILE_BYTES {
        return Err(format!("{name} は {max_mb} MB を超えています"));
    }
    let modified_ms = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis());
    let mime = guess_mime(&name).map(str::to_owned);
    let dedup = Some(DedupKey {
        name: name.clone(),
        size: bytes.len(),
        modified_ms,
    });
    Ok(IncomingFile {
        name,
        mime,
        dedup,
        bytes,
    })
}

/// Whether `text` is a shell input (`!`) with nothing after `!`.
pub fn empty_shell_input(text: &str) -> bool {
    let trimmed = text.trim_start();
    trimmed.strip_prefix('!').is_some_and(|rest| rest.trim().is_empty())
}

/// Whether the send button should act as "Stop" instead of "Send" (gasho-web `prompt-input.tsx`).
pub fn is_stop_shown(busy: bool, managed: bool, text: &str, attachments_len: usize) -> bool {
    busy && managed && text.trim().is_empty() && attachments_len == 0
}

/// Validates whether a message with `text` and `attachments` can be sent now.
pub fn validate_send(text: &str, attachments: &AttachmentQueue, over_limit: bool) -> Result<(), &'static str> {
    if over_limit {
        return Err("入力が長すぎます");
    }
    let shell = is_shell_input(text);
    if shell {
        if empty_shell_input(text) {
            return Err("");
        }
        if !attachments.is_empty() {
            return Err("シェルのコマンドには、ファイルを添付できません。添付を外してください。");
        }
        return Ok(());
    }
    if text.trim().is_empty() && attachments.is_empty() {
        return Err("");
    }
    if attachments.total_bytes() > MAX_TOTAL_BYTES {
        return Err("添付できるのは、合わせて 10 MB までです。");
    }
    Ok(())
}

/// Whether the composer has sendable content (matches gasho-web `PromptInput` `sendable`).
pub fn can_send(text: &str, attachments_len: usize, over_limit: bool) -> bool {
    if over_limit {
        return false;
    }
    if is_shell_input(text) {
        !empty_shell_input(text)
    } else {
        !text.trim().is_empty() || attachments_len > 0
    }
}

/// Classifies a file into a preview kind, matching gasho-web's `kindOf`.
pub fn kind_of(name: &str, mime: Option<&str>) -> FileKind {
    let lower_mime = mime.unwrap_or("").to_ascii_lowercase();
    if lower_mime.starts_with("image/") {
        return FileKind::Image;
    }
    if lower_mime == "application/pdf" {
        return FileKind::Pdf;
    }
    let ext = extension_lower(name);
    match ext.as_deref() {
        Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "tif" | "tiff") => FileKind::Image,
        Some("pdf") => FileKind::Pdf,
        Some("zip" | "tar" | "gz" | "rar" | "7z") => FileKind::Archive,
        Some("csv" | "xls" | "xlsx" | "json" | "tsv") => FileKind::Data,
        Some(
            "ts" | "tsx" | "js" | "jsx" | "py" | "rb" | "go" | "rs" | "java" | "c" | "cpp" | "cs" | "php" | "sh"
            | "html" | "css" | "md" | "txt" | "yml" | "yaml" | "sql",
        ) => FileKind::Code,
        _ if lower_mime.starts_with("text/") => FileKind::Code,
        _ => FileKind::File,
    }
}

/// Guesses a MIME type from a filename extension (for image preview decoding and classification).
pub fn guess_mime(name: &str) -> Option<&'static str> {
    match extension_lower(name).as_deref()? {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        "svg" => Some("image/svg+xml"),
        "bmp" => Some("image/bmp"),
        "tif" | "tiff" => Some("image/tiff"),
        "pdf" => Some("application/pdf"),
        "txt" | "md" | "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go" | "sh" | "css" | "html" | "yml" | "yaml"
        | "sql" | "csv" | "tsv" => Some("text/plain"),
        "json" => Some("application/json"),
        _ => None,
    }
}

fn extension_lower(name: &str) -> Option<String> {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let (_, ext) = base.rsplit_once('.')?;
    (!ext.is_empty()).then(|| ext.to_ascii_lowercase())
}

/// Formats a byte count for attachment chips, matching gasho-web's `formatBytes`.
pub fn format_bytes(n: usize) -> String {
    if n < 1024 {
        return format!("{n} B");
    }
    if n < 1024 * 1024 {
        let kb = n as f64 / 1024.0;
        return if n < 10240 {
            format!("{kb:.1} KB")
        } else {
            format!("{kb:.0} KB")
        };
    }
    format!("{:.1} MB", n as f64 / 1024.0 / 1024.0)
}

/// Encodes `bytes` in standard Base64 (RFC 4648 with `=` padding).
pub fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// Returns the filename component of a slash- or backslash-separated remote path.
pub fn remote_file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).find(|n| !n.is_empty()).unwrap_or(path)
}
