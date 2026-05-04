use leptos::prelude::*;
use leptos_router::components::*;
use leptos_router::path;
use crate::components::{
    nav_bar::NavBar,
    player_bar::PlayerBar,
};
use crate::pages::{
    library::LibraryPage,
    artists::ArtistsPage,
    albums::AlbumsPage,
    album_detail::AlbumDetailPage,
    search::SearchPage,
    playlists::PlaylistsPage,
    playlist_detail::PlaylistDetailPage,
};
use crate::state::PlayerState;

#[component]
pub fn App() -> impl IntoView {
    let player_state = PlayerState::new();
    provide_context(player_state);

    view! {
        <Router>
            <div id="root" style="display:flex;flex-direction:column;height:100vh">
                <div class="layout" style="flex:1;overflow:hidden">
                    <NavBar />
                    <main class="main-content">
                        <Routes fallback=|| view! { <p>"Not found"</p> }>
                            <Route path=path!("/")              view=LibraryPage />
                            <Route path=path!("/artists")       view=ArtistsPage />
                            <Route path=path!("/albums")        view=AlbumsPage />
                            <Route path=path!("/albums/:id")    view=AlbumDetailPage />
                            <Route path=path!("/playlists")     view=PlaylistsPage />
                            <Route path=path!("/playlists/:id") view=PlaylistDetailPage />
                            <Route path=path!("/search")        view=SearchPage />
                        </Routes>
                    </main>
                </div>
                <PlayerBar />
            </div>
        </Router>
    }
}
