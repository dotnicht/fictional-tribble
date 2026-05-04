use leptos::prelude::*;
use crate::api::list_artists;
use crate::components::artist_card::ArtistCard;

#[component]
pub fn ArtistsPage() -> impl IntoView {
    let artists = LocalResource::new(|| async { list_artists(0, 200).await });

    view! {
        <div>
            <h1>"Artists"</h1>
            <Suspense fallback=|| view! { <p>"Loading..."</p> }>
                {move || artists.map(|r| match r {
                    Err(e) => view! { <p>{e.clone()}</p> }.into_any(),
                    Ok(data) => view! {
                        <div class="card-grid">
                            {data.artists.iter().cloned().map(|a| view! { <ArtistCard artist=a /> }).collect_view()}
                        </div>
                    }.into_any(),
                })}
            </Suspense>
        </div>
    }
}
