use leptos::prelude::*;
use crate::api::search;
use crate::components::track_row::TrackRow;

#[component]
pub fn SearchPage() -> impl IntoView {
    let query = RwSignal::new(String::new());

    let results = LocalResource::new(move || {
        let q = query.get();
        async move {
            if q.trim().is_empty() {
                return Ok(Default::default());
            }
            search(&q).await
        }
    });

    view! {
        <div>
            <h1>"Search"</h1>
            <div class="search-bar">
                <input
                    type="search"
                    placeholder="Search tracks, albums, artists…"
                    prop:value=move || query.get()
                    on:input=move |ev| query.set(event_target_value(&ev))
                />
            </div>
            <Suspense fallback=|| view! { <p>"Searching..."</p> }>
                {move || results.map(|r| match r {
                    Err(e) => view! { <p>{e.clone()}</p> }.into_any(),
                    Ok(data) => view! {
                        <div>
                            {if !data.tracks.is_empty() {
                                view! {
                                    <h2>"Tracks"</h2>
                                    <table class="track-list">
                                        <thead><tr><th>"#"</th><th>"Title"</th><th>"Artist"</th><th>"Album"</th><th>"Duration"</th></tr></thead>
                                        <tbody>
                                            {data.tracks.iter().cloned().enumerate().map(|(i, t)| view! { <TrackRow track=t index=i /> }).collect_view()}
                                        </tbody>
                                    </table>
                                }.into_any()
                            } else { view! { <span /> }.into_any() }}
                            {if !data.albums.is_empty() {
                                view! {
                                    <h2 style="margin-top:1.5rem">"Albums"</h2>
                                    <ul>{data.albums.iter().cloned().map(|a| view! {
                                        <li><a href=format!("/albums/{}", a.id)>{a.title} " – " {a.artist_name}</a></li>
                                    }).collect_view()}</ul>
                                }.into_any()
                            } else { view! { <span /> }.into_any() }}
                            {if !data.artists.is_empty() {
                                view! {
                                    <h2 style="margin-top:1.5rem">"Artists"</h2>
                                    <ul>{data.artists.iter().cloned().map(|a| view! {
                                        <li><a href=format!("/artists/{}", a.id)>{a.name}</a></li>
                                    }).collect_view()}</ul>
                                }.into_any()
                            } else { view! { <span /> }.into_any() }}
                        </div>
                    }.into_any(),
                })}
            </Suspense>
        </div>
    }
}
