use leptos::prelude::*;
use crate::api::list_albums;
use crate::components::album_card::AlbumCard;

#[component]
pub fn AlbumsPage() -> impl IntoView {
    let albums = LocalResource::new(|| async { list_albums(0, 100).await });

    view! {
        <div>
            <h1>"Albums"</h1>
            <Suspense fallback=|| view! { <p>"Loading..."</p> }>
                {move || albums.map(|r| match r {
                    Err(e) => view! { <p>{e.clone()}</p> }.into_any(),
                    Ok(data) => view! {
                        <div class="card-grid">
                            {data.albums.iter().cloned().map(|a| view! { <AlbumCard album=a /> }).collect_view()}
                        </div>
                    }.into_any(),
                })}
            </Suspense>
        </div>
    }
}
