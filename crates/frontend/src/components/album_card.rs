use leptos::prelude::*;
use leptos_router::components::A;
use crate::api::Album;

#[component]
pub fn AlbumCard(album: Album) -> impl IntoView {
    let href = format!("/albums/{}", album.id);
    let cover_url = if album.has_cover {
        format!("/albums/{}/cover", album.id)
    } else {
        String::new()
    };

    view! {
        <A href=href attr:class="card">
            {if album.has_cover {
                view! { <img src=cover_url alt="cover" /> }.into_any()
            } else {
                view! { <div style="aspect-ratio:1;background:var(--surface2);border-radius:4px;margin-bottom:.5rem" /> }.into_any()
            }}
            <div class="card-title">{album.title}</div>
            <div class="card-sub">{album.artist_name} " · " {album.year.to_string()}</div>
        </A>
    }
}
