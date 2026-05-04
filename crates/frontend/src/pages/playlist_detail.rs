use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use crate::api::get_playlist;
use crate::components::track_row::TrackRow;
use crate::state::{PlayerState, TrackInfo};

#[component]
pub fn PlaylistDetailPage() -> impl IntoView {
    let params = use_params_map();
    let playlist_id = move || params.with(|p| p.get("id").map(|s| s.clone()).unwrap_or_default());

    let detail = LocalResource::new(move || {
        let id = playlist_id();
        async move { get_playlist(&id).await }
    });
    let player = use_context::<PlayerState>().expect("PlayerState");

    view! {
        <div>
            <Suspense fallback=|| view! { <p>"Loading..."</p> }>
                {move || detail.map(|r| match r {
                    Err(e) => view! { <p>{e.clone()}</p> }.into_any(),
                    Ok(data) => {
                        let track_infos: Vec<TrackInfo> = data.tracks.iter().map(|t| TrackInfo {
                            id: t.id.clone(),
                            title: t.title.clone(),
                            artist_name: t.artist_name.clone(),
                            album_title: t.album_title.clone(),
                            duration_secs: t.duration_secs,
                        }).collect();
                        let p = player.clone();
                        let ti = track_infos.clone();

                        view! {
                            <div style="display:flex;align-items:center;gap:1rem;margin-bottom:1.5rem">
                                <h1>{data.playlist.name.clone()}</h1>
                                <button on:click=move |_| { p.play_queue(ti.clone(), 0); }>"▶ Play All"</button>
                            </div>
                            <table class="track-list">
                                <thead><tr><th>"#"</th><th>"Title"</th><th>"Artist"</th><th>"Album"</th><th>"Duration"</th></tr></thead>
                                <tbody>
                                    {data.tracks.iter().cloned().enumerate().map(|(i, t)| view! { <TrackRow track=t index=i /> }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any()
                    }
                })}
            </Suspense>
        </div>
    }
}
