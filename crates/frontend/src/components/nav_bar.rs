use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

#[component]
pub fn NavBar() -> impl IntoView {
    let location = use_location();

    let nav_class = move |href: &'static str| {
        let path = location.pathname.get();
        if href == "/" && path == "/" {
            "active"
        } else if href != "/" && path.starts_with(href) {
            "active"
        } else {
            ""
        }
    };

    view! {
        <nav class="sidebar">
            <nav>
                <A href="/"          attr:class=move || nav_class("/")         >"Library"</A>
                <A href="/artists"   attr:class=move || nav_class("/artists")  >"Artists"</A>
                <A href="/albums"    attr:class=move || nav_class("/albums")   >"Albums"</A>
                <A href="/playlists" attr:class=move || nav_class("/playlists")>"Playlists"</A>
                <A href="/search"    attr:class=move || nav_class("/search")   >"Search"</A>
            </nav>
        </nav>
    }
}
