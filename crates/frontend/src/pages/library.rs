use leptos::prelude::*;
use crate::api::list_tracks;
use crate::components::track_row::TrackRow;
use crate::state::PlayerState;

#[component]
pub fn LibraryPage() -> impl IntoView {
    let page = RwSignal::new(0i32);
    let per_page = 50i32;

    let tracks = LocalResource::new(move || async move {
        list_tracks(page.get(), per_page, None).await
    });

    let player = use_context::<PlayerState>().expect("PlayerState");

    view! {
        <div>
            <h1>"Library"</h1>
            <Suspense fallback=|| view! { <p>"Loading..."</p> }>
                {move || tracks.map(|result| match result {
                    Err(e) => view! { <p class="error">{e.clone()}</p> }.into_any(),
                    Ok(data) => {
                        let p = player.clone();
                        let total = data.total;
                        let tracks_list = data.tracks.clone();

                        view! {
                            <table class="track-list">
                                <thead>
                                    <tr>
                                        <th>"#"</th>
                                        <th>"Title"</th>
                                        <th>"Artist"</th>
                                        <th>"Album"</th>
                                        <th>"Duration"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {tracks_list.into_iter().enumerate().map(|(i, t)| {
                                        let _p2 = p.clone();
                                        view! { <TrackRow track=t index=i /> }
                                    }).collect_view()}
                                </tbody>
                            </table>
                            <div style="margin-top:1rem;display:flex;gap:.5rem">
                                <button
                                    disabled=move || page.get() == 0
                                    on:click=move |_| page.update(|p| *p -= 1)>
                                    "← Prev"
                                </button>
                                <button
                                    disabled=move || (total as i32) <= (page.get() + 1) * per_page
                                    on:click=move |_| page.update(|p| *p += 1)>
                                    "Next →"
                                </button>
                            </div>
                        }.into_any()
                    }
                })}
            </Suspense>
        </div>
    }
}
