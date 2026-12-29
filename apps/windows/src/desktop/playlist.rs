//! A single local selection may have numbered siblings. Explicit lists keep their order.
use player_core::Media;
use std::{fs, os::windows::fs::MetadataExt, path::Path};
use windows::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_REPARSE_POINT, FILE_ATTRIBUTE_SYSTEM,
};

pub(super) const LIMIT: usize = 4096;

pub(super) fn video(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|s| s.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some(
            "mkv"
                | "mp4"
                | "mov"
                | "avi"
                | "webm"
                | "m4v"
                | "ts"
                | "m2ts"
                | "mts"
                | "mpg"
                | "mpeg"
                | "wmv"
                | "flv"
                | "ogv"
                | "vob"
                | "3gp"
        )
    )
}

#[derive(Debug, PartialEq, Eq)]
enum Family {
    Seasons(String),
    Numbered(String),
    Titled(String),
}

type Position = (u32, u32);

fn prefix(s: &str) -> String {
    s.split(|c: char| c.is_whitespace() || "._-–—[(".contains(c))
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn number(s: &str) -> Option<(u32, &str)> {
    let end = s.bytes().take_while(u8::is_ascii_digit).count();
    Some((s[..end].parse().ok()?, &s[end..]))
}

fn series(path: &Path) -> Option<(Family, Position)> {
    if !video(path) {
        return None;
    }
    let stem = path.file_stem()?.to_str()?.to_lowercase();
    // Prefer explicit episode markers over years or digits embedded in the show title.
    for (i, _) in stem.match_indices('s') {
        let tail = &stem[i + 1..];
        if let Some((season, rest)) = number(tail)
            && let Some((episode, _)) = rest
                .trim_start_matches([' ', '.', '_', '-'])
                .strip_prefix('e')
                .and_then(number)
        {
            return Some((Family::Seasons(prefix(&stem[..i])), (season, episode)));
        }
    }
    for (i, _) in stem.match_indices(|c: char| c.is_ascii_digit()) {
        let before = &stem[..i];
        if before.ends_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let Some((n, rest)) = number(&stem[i..]) else {
            continue;
        };
        if let Some((episode, _)) = rest.strip_prefix('x').and_then(number)
            && n < 100
        {
            return Some((Family::Seasons(prefix(before)), (n, episode)));
        }
        // Do not treat years, resolutions or codec tags as episode numbers.
        if rest.starts_with(char::is_alphanumeric) || (1900..=2099).contains(&n) {
            continue;
        }
        let title = prefix(before);
        if title.is_empty() && !rest.is_empty() && !rest.starts_with([' ', '.', '_', '-'])
            || matches!(title.as_str(), "av" | "vp")
            || (matches!(n, 264..=266) && before.ends_with(['x', 'h']))
        {
            continue;
        }
        return Some((Family::Numbered(title), (0, n)));
    }
    // A spaced dash is a strong boundary for unnumbered parts. A shared
    // first word alone would pull unrelated movies into the queue.
    let (title, _) = stem.split_once(" - ")?;
    let title = prefix(title);
    (!title.is_empty()).then_some((Family::Titled(title), (0, 0)))
}

pub(super) struct Playlist {
    pub files: Vec<Media>,
    pub current: usize,
}

impl Playlist {
    pub fn explicit(files: Vec<Media>) -> Self {
        Self { files, current: 0 }
    }

    pub fn discover(files: Vec<Media>) -> Self {
        if let [selected] = files.as_slice()
            && let Some((current, mut queue)) = siblings(Path::new(selected.path()))
        {
            queue.splice(current..current, files);
            return Self {
                files: queue,
                current,
            };
        }
        Self::explicit(files)
    }
}

fn siblings(path: &Path) -> Option<(usize, Vec<Media>)> {
    let (family, position) = series(path)?;
    let entries = fs::read_dir(path.parent()?).ok()?;
    let skip = (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM | FILE_ATTRIBUTE_REPARSE_POINT).0;
    let mut matches = Vec::new();
    for (i, entry) in entries.enumerate() {
        // Avoid a partial queue in oversized directories.
        if i >= LIMIT {
            return None;
        }
        let Ok(entry) = entry else { continue };
        let candidate = entry.path();
        if candidate == path {
            continue;
        }
        if let Some((key, order)) = series(&candidate)
            && key == family
            && entry
                .metadata()
                .is_ok_and(|m| m.is_file() && m.file_attributes() & skip == 0)
            && let Ok(media) = Media::open(&candidate)
            && Path::new(media.path()) == candidate
        {
            matches.push(((order, entry.file_name().to_str()?.to_lowercase()), media));
        }
    }
    if matches.is_empty() {
        return None;
    }
    let selected = (position, path.file_name()?.to_str()?.to_lowercase());
    matches.sort_by(|a, b| a.0.cmp(&b.0));
    let current = matches.partition_point(|(key, _)| key < &selected);
    Some((
        current,
        matches.into_iter().map(|(_, media)| media).collect(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn series_prefixes() {
        for (a, b) in [
            ("Show.S01E02.1080p.mkv", "SHOW 1x10 - End.mp4"),
            (
                "[Team] Étoile - 01 [1080p].mkv",
                "[Team] étoile - 12 [720p].MKV",
            ),
            ("Lesson_EP2.webm", "Lesson ep 10.mp4"),
            ("Camera0001.mov", "Camera2.MOV"),
            ("01 - First.mp4", "02 - Second.mkv"),
            ("Film - Intro.mp4", "Film - Outro.mp4"),
        ] {
            let (first, start) = series(Path::new(a)).unwrap();
            let (next, end) = series(Path::new(b)).unwrap();
            assert_eq!(first, next, "{a} and {b}");
            assert!(start <= end);
        }
        for name in [
            "Film (2024).mkv",
            "Film 1080p x265.mp4",
            "Show S01E01.srt",
            "Show 01.mp3",
            "Random film.mkv",
        ] {
            assert_eq!(series(Path::new(name)), None, "{name}");
        }
    }

    #[test]
    fn discover_local_videos_in_order_without_replacing_the_selection() {
        let dir = std::env::temp_dir().join(format!("minframe-playlist-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let names = [
            "Show.S01E01.mkv",
            "show S01E2.mp4",
            "Show.S01E10.mkv",
            "Show S02E01.webm",
            "Show Extra S01E03.mp4",
            "Show S01E03.srt",
            "Show S01E03.mp3",
            "Show S01E03.m3u",
        ];
        for name in names {
            fs::write(dir.join(name), []).unwrap();
        }
        fs::create_dir(dir.join("Show S01E04.mkv")).unwrap();
        let open = |i: usize| Media::open(dir.join(names[i])).unwrap();
        let list = Playlist::discover(vec![open(1)]);
        let explicit = Playlist::discover(vec![open(2), open(0)]);
        for name in names {
            fs::remove_file(dir.join(name)).unwrap();
        }
        fs::remove_dir(dir.join("Show S01E04.mkv")).unwrap();
        fs::remove_dir(dir).unwrap();
        assert_eq!(list.current, 1);
        let items = |list: &Playlist| {
            list.files
                .iter()
                .map(|m| {
                    Path::new(m.path())
                        .file_name()
                        .unwrap()
                        .to_str()
                        .unwrap()
                        .to_owned()
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(items(&list), names[..4]);
        assert_eq!(items(&explicit), [names[2], names[0]]);
        assert_eq!(explicit.current, 0);
    }
}
