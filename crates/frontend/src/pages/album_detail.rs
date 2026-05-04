use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use crate::api::get_album;
use crate::components::track_row::TrackRow;
use crate::state::{PlayerState, TrackInfo};

#[component]
pub fn AlbumDetailPage() -> impl IntoView {
    let params = use_params_map();
    let album_id = move || params.with(|p| p.get("id").map(|s| s.clone()).unwrap_or_default());

    let detail = LocalResource::new(move || {
        let id = album_id();
        async move { get_album(&id).await }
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
                            album_title: data.album.title.clone(),
                            duration_secs: t.duration_secs,
                        }).collect();
                        let p = player.clone();
                        let ti = track_infos.clone();

                        view! {
                            <div style="display:flex;gap:1.5rem;margin-bottom:1.5rem;align-items:flex-end">
                                {if data.album.has_cover {
                                    view! { <img src=format!("/albums/{}/cover", data.album.id) alt="cover"
                                        style="width:180px;height:180px;object-fit:cover;border-radius:6px" /> }.into_any()
                                } else {
                                    view! { <div style="width:180px;height:180px;background:var(--surface2);border-radius:6px" /> }.into_any()
                                }}
                                <div>
                                    <div style="font-size:2rem;font-weight:700">{data.album.title.clone()}</div>
                                    <div style="color:var(--muted)">{data.album.artist_name.clone()} " · " {data.album.year.to_string()}</div>
                                    <button style="margin-top:.75rem"
                                        on:click=move |_| { p.play_queue(ti.clone(), 0); }
                                    >"▶ Play All"</button>
                                </div>
                            </div>
                            <table class="track-list">
                                <thead>
                                    <tr><th>"#"</th><th>"Title"</th><th>"Artist"</th><th>"Duration"</th></tr>
                                </thead>
                                <tbody>
                                    {data.tracks.iter().cloned().enumerate().map(|(i, t)| view! {
                                        <TrackRow track=t index=i />
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any()
                    }
                })}
            </Suspense>
        </div>
    }
}
