//! Mixe: zehn Listen aus dem Hörverhalten – fünf nach deinem Geschmack, fünf wechselnde
//! Richtungen mit neuen Titeln (z. B. Phonk), die einzeln eingeschaltet werden.

use crate::api;
use crate::components::common::*;
use crate::components::tracks::TrackList;
use crate::i18n::{tr, trf};
use crate::pages::LoadError;
use crate::{player, state};
use dioxus::prelude::*;
use nrzmusic_types::{Mix, MixInfo, MixKind, MixToggle};

#[component]
pub fn Mixes() -> Element {
    let mut list = use_resource(move || async move { api::get::<Vec<MixInfo>>("/mixes").await });
    let yt = state::youtube_enabled();
    rsx! {
        PageHeader { title: tr("Mixe"), description: tr("Zehn Mixe aus dem, was du hörst. Die Richtungen unten wechseln jede Woche und bringen neue Titel – schalte ein, was dir gefällt.") }
        match &*list.read() {
            None => rsx! { Loading {} },
            Some(Err(e)) => rsx! { LoadError { message: e.to_string() } },
            Some(Ok(items)) => {
                let items = items.clone();
                let (taste, random): (Vec<_>, Vec<_>) = items.into_iter().partition(|m| m.kind == MixKind::Taste);
                rsx! {
                    div { class: "flex flex-col gap-8",
                        section {
                            h2 { class: "mb-3 text-lg font-semibold tracking-tight", {tr("Nach deinem Geschmack")} }
                            div { class: "grid gap-4 lg:grid-cols-2",
                                for m in taste { MixCard { key: "{m.id}", info: m, on_toggle: move |_| list.restart(), youtube: yt } }
                            }
                        }
                        section {
                            h2 { class: "text-lg font-semibold tracking-tight", {tr("Neue Richtungen")} }
                            p { class: "mb-3 text-sm text-muted-foreground", {tr("Titel, die du noch nicht kennst und die zu deinem Geschmack passen. Jede Woche andere Richtungen.")} }
                            if !yt {
                                Callout { text: tr("Dafür braucht es YouTube Music – in den Einstellungen einschalten.") }
                            }
                            div { class: "grid gap-4 lg:grid-cols-2",
                                for m in random { MixCard { key: "{m.id}", info: m, on_toggle: move |_| list.restart(), youtube: yt } }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn MixCard(info: MixInfo, on_toggle: EventHandler<()>, youtube: bool) -> Element {
    let id = info.id.clone();
    let enabled = info.enabled;
    let needs_yt = info.kind == MixKind::Random && !youtube;
    let mut open = use_signal(|| false);
    let mut mix = use_resource(move || {
        let id = info.id.clone();
        async move {
            if !enabled {
                return None;
            }
            api::get::<Mix>(&format!("/mixes/{id}")).await.ok()
        }
    });
    let toggle_id = id.clone();
    let toggle = move |on: bool| {
        let id = toggle_id.clone();
        spawn(async move {
            let _ = api::put::<Vec<MixInfo>, _>(&format!("/mixes/{id}"), &MixToggle { enabled: on }).await;
            on_toggle.call(());
        });
    };
    let tracks = mix.read().clone().flatten().map(|m| m.tracks).unwrap_or_default();
    let art: Vec<Option<String>> = tracks.iter().take(4).map(|t| t.artwork_url(200)).collect();
    let play = tracks.clone();
    let loading = enabled && mix.read().is_none();
    rsx! {
        div { class: "overflow-hidden rounded-xl border bg-card",
            div { class: "flex items-center gap-4 p-4",
                div { class: "grid size-20 shrink-0 grid-cols-2 gap-0.5 overflow-hidden rounded-lg bg-muted",
                    for (i , a) in art.iter().cloned().enumerate() {
                        Cover { key: "{i}", src: a, class: "size-full rounded-none" }
                    }
                    if art.is_empty() {
                        div { class: "col-span-2 row-span-2 grid place-items-center text-muted-foreground", icons::Shuffle { class: "size-7" } }
                    }
                }
                div { class: "min-w-0 flex-1",
                    h3 { class: "truncate font-semibold", {tr(&info.title)} }
                    p { class: "line-clamp-2 text-sm text-muted-foreground", {tr(&info.description)} }
                    if enabled && !tracks.is_empty() {
                        p { class: "mt-0.5 text-xs text-muted-foreground", {trf("{0} Titel", &[&tracks.len()])} }
                    }
                }
                Toggle { checked: enabled, disabled: needs_yt, onchange: toggle }
            }
            if enabled {
                div { class: "flex flex-wrap items-center gap-2 border-t px-4 py-2.5",
                    button { class: "{btn(BTN_PRIMARY)} rounded-full {BTN_SM}", disabled: tracks.is_empty(), onclick: move |_| player::play_feed(play.clone(), 0),
                        icons::Play { class: "size-4 fill-current" } {tr("Abspielen")}
                    }
                    button { class: "{btn(BTN_GHOST)} rounded-full {BTN_SM}", title: tr("Neu mischen"), onclick: move |_| mix.restart(), icons::RefreshCw { class: "size-4" } }
                    button { class: "{btn(BTN_GHOST)} {BTN_SM} ml-auto", disabled: tracks.is_empty(), onclick: move |_| open.set(!open()),
                        if open() { {tr("Ausblenden")} } else { {tr("Titel zeigen")} }
                    }
                }
                if loading {
                    div { class: "px-4 pb-4", Loading {} }
                } else if tracks.is_empty() {
                    p { class: "px-4 pb-4 text-sm text-muted-foreground", {tr("Noch keine Titel – hör ein paar Songs und versuch es später noch einmal.")} }
                } else if open() {
                    div { class: "border-t p-2", TrackList { tracks: tracks.clone() } }
                }
            }
        }
    }
}
