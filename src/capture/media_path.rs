use std::path::{Path, PathBuf};

use anyhow::Result;
use time::{Date, Month, OffsetDateTime, UtcOffset};

const PHOTO_PREFIX: &str = "Photo from";

pub(super) fn photo_path(picture_dir: &Path) -> Result<PathBuf> {
    timestamped_media_path(picture_dir, PHOTO_PREFIX, "jpg")
}

pub(super) fn video_path(video_dir: &Path) -> Result<PathBuf> {
    timestamped_media_path(video_dir, "Recording from", "mp4")
}

fn timestamped_media_path(dir: &Path, prefix: &str, extension: &str) -> Result<PathBuf> {
    let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
    let timestamp = media_timestamp(now);
    Ok(dir.join(format!("{prefix} {timestamp}.{extension}")))
}

pub(crate) fn gallery_photo_date(path: &Path) -> Option<Date> {
    capture_date_from_name(path).or_else(|| {
        let modified = OffsetDateTime::from(path.metadata().ok()?.modified().ok()?);
        let offset = UtcOffset::local_offset_at(modified).unwrap_or(UtcOffset::UTC);
        Some(modified.to_offset(offset).date())
    })
}

fn capture_date_from_name(path: &Path) -> Option<Date> {
    let timestamp = path
        .file_stem()?
        .to_str()?
        .strip_prefix(PHOTO_PREFIX)?
        .strip_prefix(' ')?;
    let (date, _) = timestamp.split_once(' ')?;
    let (year, month_day) = date.split_once('-')?;
    let (month, day) = month_day.split_once('-')?;
    Date::from_calendar_date(
        year.parse().ok()?,
        Month::try_from(month.parse::<u8>().ok()?).ok()?,
        day.parse().ok()?,
    )
    .ok()
}

fn media_timestamp(now: OffsetDateTime) -> String {
    format!(
        "{:04}-{:02}-{:02} {:02}-{:02}-{:02}.{:06}",
        now.year(),
        u8::from(now.month()),
        now.day(),
        now.hour(),
        now.minute(),
        now.second(),
        now.microsecond()
    )
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::*;
    use time::{Date, Month, PrimitiveDateTime, Time};

    #[test]
    fn photo_path_uses_gnome_style_name() {
        let path = photo_path(Path::new("/tmp/camilo-pictures")).expect("path should be generated");
        let name = path.file_name().and_then(OsStr::to_str).unwrap();

        assert!(path.starts_with("/tmp/camilo-pictures"));
        assert!(name.starts_with("Photo from "));
        assert!(name.ends_with(".jpg"));
    }

    #[test]
    fn video_path_uses_gnome_style_name() {
        let path = video_path(Path::new("/tmp/camilo-videos")).expect("path should be generated");
        let name = path.file_name().and_then(OsStr::to_str).unwrap();

        assert!(path.starts_with("/tmp/camilo-videos"));
        assert!(name.starts_with("Recording from "));
        assert!(name.ends_with(".mp4"));
    }

    #[test]
    fn media_timestamp_uses_gnome_style_shape() {
        let timestamp = media_timestamp(
            PrimitiveDateTime::new(
                Date::from_calendar_date(2025, Month::November, 24).unwrap(),
                Time::from_hms_micro(11, 0, 27, 764326).unwrap(),
            )
            .assume_utc(),
        );

        assert_eq!(timestamp, "2025-11-24 11-00-27.764326");
    }

    #[test]
    fn gallery_photo_date_uses_the_capture_date_from_the_filename() {
        let date = gallery_photo_date(Path::new("Photo from 2024-02-29 23-59-00.123456.jpg"));

        assert_eq!(
            date,
            Some(Date::from_calendar_date(2024, Month::February, 29).unwrap())
        );
        assert_eq!(
            capture_date_from_name(Path::new("Photo from 2025-02-29 23-59-00.jpg")),
            None
        );
    }
}
