use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use crate::api::{list_playlists, create_playlist};

#[component]
pub fn PlaylistsPage() -> impl IntoView {
    let new_name = RwSignal::new(String::new());
    let refetch = RwSignal::new(0u32);

    let playlists = LocalResource::new(move || {
        let _ = refetch.get();
        async move { list_playlists().await }
    });

    view! {
        <div>
            <h1>"Playlists"</h1>
            <div style="display:flex;gap:.5rem;margin-bottom:1.5rem">
                <input
                    type="text"
                    placeholder="New playlist name…"
                    prop:value=move || new_name.get()
                    on:input=move |ev| new_name.set(event_target_value(&ev))
                    style="padding:.5rem;background:var(--surface);border:1px solid var(--surface2);border-radius:4px;color:var(--text)"
                />
                <button on:click=move |_| {
                    let name = new_name.get();
                    if name.trim().is_empty() { return; }
                    spawn_local(async move {
                        let _ = create_playlist(&name).await;
                        new_name.set(String::new());
                        refetch.update(|n| *n += 1);
                    });
                }>"Create"</button>
            </div>
            <Suspense fallback=|| view! { <p>"Loading..."</p> }>
                {move || playlists.map(|r| match r {
                    Err(e) => view! { <p>{e.clone()}</p> }.into_any(),
                    Ok(data) => view! {
                        <div class="card-grid">
                            {data.playlists.iter().cloned().map(|pl| {
                                let href = format!("/playlists/{}", pl.id);
                                view! {
                                    <A href=href attr:class="card">
                                        <div class="card-title">{pl.name}</div>
                                        <div class="card-sub">{pl.track_count.to_string()} " tracks"</div>
                                    </A>
                                }
                            }).collect_view()}
                        </div>
                    }.into_any(),
                })}
            </Suspense>
        </div>
    }
}
