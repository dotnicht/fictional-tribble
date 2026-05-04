use leptos::prelude::*;
use leptos_router::components::A;
use crate::api::Artist;

#[component]
pub fn ArtistCard(artist: Artist) -> impl IntoView {
    let href = format!("/artists/{}", artist.id);
    view! {
        <A href=href attr:class="card">
            <div class="card-title">{artist.name}</div>
        </A>
    }
}
