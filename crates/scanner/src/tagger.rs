use std::path::Path;
use std::time::UNIX_EPOCH;
use lofty::prelude::*;
use lofty::probe::Probe;
use shared::models::TrackMetadata;

pub fn extract_metadata(path: &Path) -> anyhow::Result<TrackMetadata> {
    let fs_meta = std::fs::metadata(path)?;
    let file_size = fs_meta.len() as i64;
    let file_mtime = fs_meta
        .modified()?
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;

    let codec = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase());

    let tagged = std::panic::catch_unwind(|| Probe::open(path)?.read())
        .map_err(|_| anyhow::anyhow!("lofty panicked reading {:?}", path))?;

    let tagged = match tagged {
        Ok(t) => t,
        Err(e) => {
            return Ok(TrackMetadata {
                file_path: path.to_string_lossy().to_string(),
                file_size,
                file_mtime,
                duration_secs: 0.0,
                title: path.file_stem().and_then(|s| s.to_str()).map(String::from),
                artist: None,
                album_artist: None,
                album: None,
                genre: None,
                track_number: None,
                disc_number: None,
                year: None,
                bitrate_kbps: None,
                sample_rate: None,
                channels: None,
                codec,
                replay_gain: None,
            });
        }
    };

    let props = tagged.properties();
    let duration_secs = props.duration().as_secs_f32();
    let bitrate_kbps = props.audio_bitrate();
    let sample_rate = props.sample_rate();
    let channels = props.channels();

    let tag = tagged.primary_tag().or_else(|| tagged.first_tag());

    let title = tag
        .and_then(|t| t.title().map(|s| s.to_string()))
        .or_else(|| path.file_stem().and_then(|s| s.to_str()).map(String::from));

    let artist = tag.and_then(|t| t.artist().map(|s| s.to_string()));
    let album  = tag.and_then(|t| t.album().map(|s| s.to_string()));
    let genre  = tag.and_then(|t| t.genre().map(|s| s.to_string()));
    let year   = tag.and_then(|t| t.year()).map(|y| y as i32);

    let track_number = tag.and_then(|t| t.track());
    let disc_number  = tag.and_then(|t| t.disk());

    // Album artist (preferred for compilation sorting)
    let album_artist = tag.and_then(|t| {
        t.get_string(&lofty::tag::ItemKey::AlbumArtist).map(String::from)
    });

    let replay_gain = tag.and_then(|t| {
        t.get_string(&lofty::tag::ItemKey::ReplayGainTrackGain)
            .and_then(|s| {
                s.trim_end_matches(" dB").trim().parse::<f32>().ok()
            })
    });

    Ok(TrackMetadata {
        file_path: path.to_string_lossy().to_string(),
        file_size,
        file_mtime,
        duration_secs,
        title,
        artist,
        album_artist,
        album,
        genre,
        track_number,
        disc_number,
        year,
        bitrate_kbps: bitrate_kbps.map(|b| b as u32),
        sample_rate,
        channels,
        codec,
        replay_gain,
    })
}
