//! Sorts files into a few types by the ending of their name. The contents are not read.

use std::ffi::OsStr;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileType {
    Video,
    Image,
    Audio,
    Document,
    Archive,
    Code,
    Program,
    Other,
}

const VIDEO: &[&str] = &["mp4", "mkv", "mov", "avi", "webm", "m4v", "mpg", "mpeg", "wmv"];
const IMAGE: &[&str] = &[
    "jpg", "jpeg", "png", "gif", "heic", "heif", "webp", "tif", "tiff", "bmp", "svg", "raw", "cr2", "cr3",
    "nef", "arw", "dng", "psd",
];
const AUDIO: &[&str] = &["mp3", "flac", "wav", "m4a", "aac", "ogg", "opus", "aif", "aiff", "m3u"];
const DOCUMENT: &[&str] = &[
    "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "odt", "ods", "odp", "pages", "numbers", "key",
    "txt", "md", "rtf", "epub", "csv", "tex",
];
const ARCHIVE: &[&str] =
    &["zip", "gz", "tgz", "xz", "bz2", "zst", "7z", "rar", "tar", "dmg", "iso", "pkg", "deb", "rpm", "jar"];
const CODE: &[&str] = &[
    "rs", "c", "h", "cpp", "hpp", "cc", "m", "swift", "go", "py", "rb", "js", "mjs", "jsx", "ts", "tsx",
    "java", "kt", "php", "sh", "html", "css", "scss", "json", "toml", "yaml", "yml", "xml", "sql", "lock",
    "map",
];
const PROGRAM: &[&str] = &[
    "exe", "dll", "so", "dylib", "a", "o", "rlib", "rmeta", "lib", "pdb", "class", "pyc", "wasm", "node",
    "bin",
];

impl FileType {
    pub const COUNT: usize = 8;
    pub const ALL: [Self; Self::COUNT] = [
        Self::Video,
        Self::Image,
        Self::Audio,
        Self::Document,
        Self::Archive,
        Self::Code,
        Self::Program,
        Self::Other,
    ];

    pub fn of(name: &OsStr) -> Self {
        let extension = Path::new(name).extension().and_then(OsStr::to_str).unwrap_or_default();
        let is_one_of = |known: &[&str]| known.iter().any(|known| known.eq_ignore_ascii_case(extension));
        Self::ALL.into_iter().find(|kind| is_one_of(kind.extensions())).unwrap_or(Self::Other)
    }

    /// The type with this label, for the command line.
    pub fn from_label(label: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.label().eq_ignore_ascii_case(label))
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Video => "Video",
            Self::Image => "Image",
            Self::Audio => "Audio",
            Self::Document => "Document",
            Self::Archive => "Archive",
            Self::Code => "Code",
            Self::Program => "Program",
            Self::Other => "Other",
        }
    }

    fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Video => VIDEO,
            Self::Image => IMAGE,
            Self::Audio => AUDIO,
            Self::Document => DOCUMENT,
            Self::Archive => ARCHIVE,
            Self::Code => CODE,
            Self::Program => PROGRAM,
            Self::Other => &[],
        }
    }
}

#[cfg(test)]
mod tests;
