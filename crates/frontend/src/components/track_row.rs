use leptos::prelude::*;
use crate::api::Track;
use crate::state::{PlayerState, TrackInfo};

fn fmt_duration(secs: f32) -> String {
    let s = secs as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

#[component]
pub fn TrackRow(track: Track, #[prop(optional)] index: Option<usize>) -> impl IntoView {
    let player = use_context::<PlayerState>().expect("PlayerState");
    let track2 = track.clone();

    view! {
        <tr on:click=move |_| {
            player.play_track(TrackInfo {
                id: track2.id.clone(),
                title: track2.title.clone(),
                artist_name: track2.artist_name.clone(),
                album_title: track2.album_title.clone(),
                duration_secs: track2.duration_secs,
            });
        }>
            <td>{index.map(|i| (i + 1).to_string())}</td>
            <td>{track.title.clone()}</td>
            <td>{track.artist_name.clone()}</td>
            <td>{track.album_title.clone()}</td>
            <td class="duration">{fmt_duration(track.duration_secs)}</td>
        </tr>
    }
}
