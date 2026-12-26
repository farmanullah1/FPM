// SPDX-License-Identifier: GPL-3.0-or-later
//! Files page rule types and classifiers ported from C# `FilesClassifier` (card V10-R3-04).

/// Tabs of the shared Files page (`FilesTab`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilesTab {
    /// Downloaded files in the user Downloads folder.
    Downloads,
    /// Files at or above the size threshold under the scan path.
    LargeFiles,
    /// Byte-identical file groups.
    Duplicates,
}

impl FilesTab {
    /// Wire name used in JSON.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Downloads => "downloads",
            Self::LargeFiles => "large",
            Self::Duplicates => "duplicates",
        }
    }

    /// Parses the wire name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "downloads" => Some(Self::Downloads),
            "large" => Some(Self::LargeFiles),
            "duplicates" => Some(Self::Duplicates),
            _ => None,
        }
    }
}

/// Large-file type filter chips (`LargeFileCategory`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LargeFileCategory {
    /// Every type.
    All,
    /// Video files.
    Video,
    /// Archives.
    Archive,
    /// Installers.
    Installer,
    /// Disk images.
    DiskImage,
    /// Everything else.
    Other,
}

impl LargeFileCategory {
    /// Wire name used in JSON.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Video => "video",
            Self::Archive => "archive",
            Self::Installer => "installer",
            Self::DiskImage => "diskImage",
            Self::Other => "other",
        }
    }

    /// Parses the wire name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "all" => Some(Self::All),
            "video" => Some(Self::Video),
            "archive" => Some(Self::Archive),
            "installer" => Some(Self::Installer),
            "diskImage" => Some(Self::DiskImage),
            "other" => Some(Self::Other),
            _ => None,
        }
    }

    /// Oracle label (`FilesClassifier.CategoryLabel`).
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Video => "Video",
            Self::Archive => "Archive",
            Self::Installer => "Installer",
            Self::DiskImage => "Disk image",
            Self::Other => "Other",
            Self::All => "All",
        }
    }
}

/// Ordering for the large-file list (`LargeFileSort`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LargeFileSort {
    /// Largest first.
    Size,
    /// Name A to Z.
    Name,
    /// Newest first.
    Modified,
    /// Folder A to Z.
    Location,
}

impl LargeFileSort {
    /// Wire name used in JSON.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Size => "size",
            Self::Name => "name",
            Self::Modified => "modified",
            Self::Location => "location",
        }
    }

    /// Parses the wire name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "size" => Some(Self::Size),
            "name" => Some(Self::Name),
            "modified" => Some(Self::Modified),
            "location" => Some(Self::Location),
            _ => None,
        }
    }
}

/// Age and type filters for Downloads (`DownloadsFilter`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadsFilter {
    /// Everything.
    All,
    /// Older than 30 days.
    OlderThan30Days,
    /// Older than 90 days.
    OlderThan90Days,
    /// Older than 180 days.
    OlderThan180Days,
    /// Installers only.
    Installers,
    /// Archives with an extracted sibling folder.
    ExtractedArchives,
}

impl DownloadsFilter {
    /// Wire name used in JSON.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::OlderThan30Days => "olderThan30Days",
            Self::OlderThan90Days => "olderThan90Days",
            Self::OlderThan180Days => "olderThan180Days",
            Self::Installers => "installers",
            Self::ExtractedArchives => "extractedArchives",
        }
    }

    /// Parses the wire name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "all" => Some(Self::All),
            "olderThan30Days" => Some(Self::OlderThan30Days),
            "olderThan90Days" => Some(Self::OlderThan90Days),
            "olderThan180Days" => Some(Self::OlderThan180Days),
            "installers" => Some(Self::Installers),
            "extractedArchives" => Some(Self::ExtractedArchives),
            _ => None,
        }
    }
}

/// Keep-copy strategy for duplicate groups (`DuplicateKeepRule`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DuplicateKeepRule {
    /// Keep the oldest copy.
    Oldest,
    /// Keep the newest copy.
    Newest,
    /// Keep the copy in the preferred folder.
    InFolder,
}

impl DuplicateKeepRule {
    /// Wire name used in JSON.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Oldest => "oldest",
            Self::Newest => "newest",
            Self::InFolder => "inFolder",
        }
    }

    /// Parses the wire name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "oldest" => Some(Self::Oldest),
            "newest" => Some(Self::Newest),
            "inFolder" => Some(Self::InFolder),
            _ => None,
        }
    }
}

const VIDEO_EXTENSIONS: &[&str] = &[
    ".mp4", ".mkv", ".avi", ".mov", ".wmv", ".webm", ".flv", ".m4v",
];
const ARCHIVE_EXTENSIONS: &[&str] = &[".zip", ".7z", ".rar", ".tar", ".gz", ".bz2", ".xz", ".zst"];
const INSTALLER_EXTENSIONS: &[&str] = &[
    ".exe",
    ".msi",
    ".msix",
    ".msixbundle",
    ".appx",
    ".appxbundle",
];
const DISK_IMAGE_EXTENSIONS: &[&str] = &[".iso", ".img", ".vhd", ".vhdx", ".wim", ".esd"];
const IMAGE_EXTENSIONS: &[&str] = &[".png", ".jpg", ".jpeg", ".bmp", ".gif", ".webp"];

/// Lower-case extension including the dot, or empty when the path has none.
#[must_use]
pub fn extension(path: &str) -> String {
    let name = path.rsplit(['\\', '/']).next().unwrap_or(path);
    match name.rfind('.') {
        Some(index) => name[index..].to_ascii_lowercase(),
        None => String::new(),
    }
}

/// File name of a Windows or Unix path (empty when the path is empty).
#[must_use]
pub fn file_name(path: &str) -> String {
    path.rsplit(['\\', '/']).next().unwrap_or(path).to_owned()
}

/// File-name stem without the extension (empty for `C:\a\` style paths).
#[must_use]
pub fn file_stem(path: &str) -> String {
    let name = file_name(path);
    if name.len() <= 1 || name.ends_with(['\\', '/']) {
        return String::new();
    }
    match name.rfind('.') {
        Some(index) => name[..index].to_owned(),
        None => name,
    }
}

/// Directory part of a path (everything before the last separator), or empty.
#[must_use]
pub fn parent_dir(path: &str) -> String {
    let trimmed = path.trim_end_matches(['\\', '/']);
    match trimmed.rfind(['\\', '/']) {
        Some(0) => trimmed[..1].to_owned(),
        Some(index) => trimmed[..index].to_owned(),
        None => String::new(),
    }
}

/// Classifies a large file by its extension (`FilesClassifier.ClassifyLargeFile`).
#[must_use]
pub fn classify_large_file(path: &str) -> LargeFileCategory {
    let ext = extension(path);
    if VIDEO_EXTENSIONS.contains(&ext.as_str()) {
        LargeFileCategory::Video
    } else if ARCHIVE_EXTENSIONS.contains(&ext.as_str()) {
        LargeFileCategory::Archive
    } else if INSTALLER_EXTENSIONS.contains(&ext.as_str()) {
        LargeFileCategory::Installer
    } else if DISK_IMAGE_EXTENSIONS.contains(&ext.as_str()) {
        LargeFileCategory::DiskImage
    } else {
        LargeFileCategory::Other
    }
}

/// True for installer extensions.
#[must_use]
pub fn is_installer(path: &str) -> bool {
    INSTALLER_EXTENSIONS.contains(&extension(path).as_str())
}

/// True for archive extensions.
#[must_use]
pub fn is_archive(path: &str) -> bool {
    ARCHIVE_EXTENSIONS.contains(&extension(path).as_str())
}

/// True for image extensions.
#[must_use]
pub fn is_image_file(path: &str) -> bool {
    IMAGE_EXTENSIONS.contains(&extension(path).as_str())
}

/// True when an archive has a sibling folder named after its stem.
#[must_use]
pub fn has_extracted_sibling(archive_path: &str, directory_exists: &dyn Fn(&str) -> bool) -> bool {
    if !is_archive(archive_path) {
        return false;
    }
    let dir = parent_dir(archive_path);
    let name = file_stem(archive_path);
    if dir.trim().is_empty() || name.trim().is_empty() {
        return false;
    }
    let separator = if dir.ends_with(['\\', '/']) { "" } else { "\\" };
    directory_exists(&format!("{dir}{separator}{name}"))
}
