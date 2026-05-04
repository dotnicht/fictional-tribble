use leptos::prelude::*;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct TrackInfo {
    pub id: String,
    pub title: String,
    pub artist_name: String,
    pub album_title: String,
    pub duration_secs: f32,
}

#[derive(Clone)]
pub struct PlayerState {
    pub current_track: RwSignal<Option<TrackInfo>>,
    pub queue: RwSignal<Vec<TrackInfo>>,
    pub queue_index: RwSignal<usize>,
    pub is_playing: RwSignal<bool>,
    pub volume: RwSignal<f64>,
    pub current_time: RwSignal<f64>,
    pub duration: RwSignal<f64>,
    pub audio_ref: NodeRef<leptos::html::Audio>,
}

impl PlayerState {
    pub fn new() -> Self {
        Self {
            current_track: RwSignal::new(None),
            queue: RwSignal::new(vec![]),
            queue_index: RwSignal::new(0),
            is_playing: RwSignal::new(false),
            volume: RwSignal::new(1.0),
            current_time: RwSignal::new(0.0),
            duration: RwSignal::new(0.0),
            audio_ref: NodeRef::new(),
        }
    }

    pub fn play_track(&self, track: TrackInfo) {
        self.current_track.set(Some(track.clone()));
        self.is_playing.set(true);
        if let Some(audio) = self.audio_ref.get() {
            let src = format!("/stream/{}", track.id);
            audio.set_src(&src);
            let _ = audio.play().expect("audio play promise");
        }
    }

    pub fn play_queue(&self, tracks: Vec<TrackInfo>, index: usize) {
        if tracks.is_empty() { return; }
        let track = tracks[index].clone();
        self.queue.set(tracks);
        self.queue_index.set(index);
        self.play_track(track);
    }

    pub fn toggle_play(&self) {
        if let Some(audio) = self.audio_ref.get() {
            if self.is_playing.get() {
                audio.pause().ok();
                self.is_playing.set(false);
            } else {
                let _ = audio.play();
                self.is_playing.set(true);
            }
        }
    }

    pub fn seek(&self, seconds: f64) {
        if let Some(audio) = self.audio_ref.get() {
            audio.set_current_time(seconds);
            self.current_time.set(seconds);
        }
    }

    pub fn next(&self) {
        let queue = self.queue.get();
        let idx = self.queue_index.get();
        if idx + 1 < queue.len() {
            let new_idx = idx + 1;
            let track = queue[new_idx].clone();
            self.queue_index.set(new_idx);
            self.play_track(track);
        }
    }

    pub fn prev(&self) {
        let queue = self.queue.get();
        let idx = self.queue_index.get();
        if idx > 0 {
            let new_idx = idx - 1;
            let track = queue[new_idx].clone();
            self.queue_index.set(new_idx);
            self.play_track(track);
        }
    }

    pub fn set_volume(&self, v: f64) {
        self.volume.set(v);
        if let Some(audio) = self.audio_ref.get() {
            audio.set_volume(v);
        }
    }
}
