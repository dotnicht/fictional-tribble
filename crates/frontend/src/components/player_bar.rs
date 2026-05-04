use leptos::prelude::*;
use crate::state::PlayerState;

fn fmt_time(secs: f64) -> String {
    let s = secs as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

#[component]
pub fn PlayerBar() -> impl IntoView {
    let player = use_context::<PlayerState>().expect("PlayerState must be provided");
    let p2 = player.clone();
    let p3 = player.clone();
    let p4 = player.clone();
    let p5 = player.clone();
    let p6 = player.clone();

    view! {
        <div class="player-bar">
            // Hidden <audio> element; controlled imperatively via NodeRef.
            <audio
                node_ref=player.audio_ref
                on:timeupdate=move |_| {
                    if let Some(a) = p2.audio_ref.get() {
                        p2.current_time.set(a.current_time());
                        let d = a.duration();
                        p2.duration.set(if d.is_nan() { 0.0 } else { d });
                    }
                }
                on:ended=move |_| { p3.next(); }
            />

            // Track info
            <div class="track-info">
                {move || player.current_track.get().map(|t| view! {
                    <div class="title">{t.title}</div>
                    <div class="artist">{t.artist_name}</div>
                })}
            </div>

            // Controls
            <div class="controls">
                <button on:click=move |_| { p4.prev(); } title="Previous">"⏮"</button>
                <button class="btn-play"
                    on:click=move |_| { p5.toggle_play(); }
                    title="Play/Pause">
                    {move || if p5.is_playing.get() { "⏸" } else { "▶" }}
                </button>
                <button on:click=move |_| { p6.next(); } title="Next">"⏭"</button>
            </div>

            // Seek bar
            {
                let p = player.clone();
                let p_seek = player.clone();
                view! {
                    <div class="progress">
                        <span>{move || fmt_time(p.current_time.get())}</span>
                        <input
                            type="range"
                            min="0"
                            prop:max=move || p.duration.get()
                            prop:value=move || p.current_time.get()
                            step="1"
                            on:input=move |ev| {
                                let v: f64 = event_target_value(&ev).parse().unwrap_or(0.0);
                                p_seek.seek(v);
                            }
                        />
                        <span>{move || fmt_time(player.duration.get())}</span>
                    </div>
                }
            }

            // Volume
            {
                let pv = player.clone();
                view! {
                    <div class="volume">
                        <span>"🔊"</span>
                        <input
                            type="range"
                            min="0"
                            max="1"
                            step="0.05"
                            prop:value=move || pv.volume.get()
                            on:input=move |ev| {
                                let v: f64 = event_target_value(&ev).parse().unwrap_or(1.0);
                                pv.set_volume(v);
                            }
                        />
                    </div>
                }
            }
        </div>
    }
}
