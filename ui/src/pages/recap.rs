//! Jahresrückblick ("Recap"): Vollbild-Geschichte mit Hörzeit, Lieblingskünstlern,
//! -titeln, -genres und Hörgewohnheiten des Jahres. Ab dem 1. Dezember sagt die Startseite
//! Bescheid (bis der Rückblick einmal geöffnet wurde), die Seitenleiste bis Silvester; in den
//! Einstellungen ist er immer zu finden.

use crate::api;
use crate::components::common::*;
use crate::i18n::{tr, trf};
use crate::pages::stats::listen_time;
use crate::{Route, player, util};
use dioxus::prelude::*;
use nrzmusic_types::{PlayableTrack, Recap};

const SEEN_KEY: &str = "nrzmusic-recap-seen-";

/// Jahr des Rückblicks, der gerade ansteht: ab Dezember das laufende Jahr, im Januar das
/// vergangene, sonst das laufende.
pub fn recap_year() -> i32 {
    let d = js_sys::Date::new_0();
    let y = d.get_full_year() as i32;
    if d.get_month() == 0 { y - 1 } else { y }
}

/// Dezember: der Rückblick steht an.
pub fn recap_season() -> bool {
    js_sys::Date::new_0().get_month() == 11
}

pub fn recap_seen(year: i32) -> bool {
    util::storage_get(&format!("{SEEN_KEY}{year}")).is_some()
}

fn mark_seen(year: i32) {
    util::storage_set(&format!("{SEEN_KEY}{year}"), "1");
}

const MONTHS: [&str; 12] =
    ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];

/// Hintergrund je Folie (Verlauf).
const BACKDROPS: [&str; 7] = [
    "linear-gradient(160deg,#1e1b4b,#7c3aed 55%,#db2777)",
    "linear-gradient(160deg,#052e16,#059669 60%,#0ea5e9)",
    "linear-gradient(160deg,#431407,#ea580c 60%,#f59e0b)",
    "linear-gradient(160deg,#172554,#2563eb 55%,#06b6d4)",
    "linear-gradient(160deg,#3b0764,#c026d3 55%,#fb7185)",
    "linear-gradient(160deg,#0f172a,#334155 50%,#6366f1)",
    "linear-gradient(160deg,#1e1b4b,#db2777 60%,#f97316)",
];

fn tz_offset() -> i64 {
    js_sys::Date::new_0().get_timezone_offset() as i64
}

fn peak_label(h: u32) -> (String, String) {
    match h {
        5..=9 => (tr("Frühaufsteher"), tr("Am liebsten am Morgen")),
        10..=13 => (tr("Mittagshörer"), tr("Am liebsten am Vormittag")),
        14..=17 => (tr("Nachmittagshörer"), tr("Am liebsten am Nachmittag")),
        18..=22 => (tr("Abendmensch"), tr("Am liebsten am Abend")),
        _ => (tr("Nachteule"), tr("Am liebsten mitten in der Nacht")),
    }
}

#[component]
pub fn RecapPage(year: i32) -> Element {
    let data = use_resource(move || async move { api::get::<Recap>(&format!("/recap?year={year}&tz={}", tz_offset())).await });
    use_hook(|| mark_seen(year));
    let nav = use_navigator();
    let close = move |_| {
        nav.push(Route::Home {});
    };
    let mut slide = use_signal(|| 0usize);

    let body = match &*data.read() {
        None => rsx! { div { class: "grid h-full place-items-center", icons::LoaderCircle { class: "size-8 animate-spin" } } },
        Some(Err(e)) => rsx! { div { class: "grid h-full place-items-center p-6 text-center", "{e}" } },
        Some(Ok(r)) if r.total_ms == 0 => rsx! {
            div { class: "grid h-full place-items-center p-8 text-center",
                div { class: "flex max-w-sm flex-col items-center gap-4",
                    icons::AudioLines { class: "size-12 opacity-80" }
                    h1 { class: "text-3xl font-bold", {trf("Dein {0}", &[&year])} }
                    p { class: "opacity-80", {tr("Für dieses Jahr gibt es noch keine Hördaten. Hör ein paar Songs – dann steht hier dein Rückblick.")} }
                    button { class: "rounded-full bg-white px-6 py-2.5 font-semibold text-black", onclick: close, {tr("Schliessen")} }
                }
            }
        },
        Some(Ok(r)) => {
            let slides = build_slides(r);
            let n = slides.len();
            let i = slide().min(n - 1);
            let (bg, content) = slides[i].clone();
            rsx! {
                div { class: "absolute inset-0 transition-[background] duration-500", style: "background: {bg}" }
                div { class: "relative flex h-full flex-col",
                    div { class: "flex gap-1 px-4 pt-[max(env(safe-area-inset-top),1rem)]",
                        for k in 0..n {
                            div { key: "{k}", class: "h-1 flex-1 overflow-hidden rounded-full bg-white/25",
                                div { class: "h-full rounded-full bg-white transition-all duration-300", style: if k <= i { "width: 100%" } else { "width: 0%" } }
                            }
                        }
                    }
                    div { class: "flex items-center justify-between px-4 py-3",
                        span { class: "text-sm font-semibold opacity-90", "nrzMusic · {year}" }
                        button { class: "grid size-9 place-items-center rounded-full bg-white/15 hover:bg-white/25", title: tr("Schliessen"), onclick: close, icons::X { class: "size-5" } }
                    }
                    div { class: "relative min-h-0 flex-1 overflow-y-auto px-6 pb-6", key: "{i}",
                        div { class: "mx-auto flex min-h-full max-w-xl flex-col justify-center gap-5 py-4 recap-in", {content} }
                        // Tippflächen: links zurück, rechts weiter (unter dem Inhalt, nur wo kein Knopf ist)
                    }
                    div { class: "flex items-center justify-between gap-3 px-4 pb-[max(env(safe-area-inset-bottom),1rem)]",
                        button { class: "rounded-full bg-white/15 px-5 py-2.5 text-sm font-medium hover:bg-white/25 disabled:opacity-30", disabled: i == 0, onclick: move |_| slide.set(i.saturating_sub(1)), {tr("Zurück")} }
                        if i + 1 < n {
                            button { class: "rounded-full bg-white px-6 py-2.5 text-sm font-semibold text-black", onclick: move |_| slide.set(i + 1), {tr("Weiter")} }
                        } else {
                            button { class: "rounded-full bg-white px-6 py-2.5 text-sm font-semibold text-black", onclick: close, {tr("Fertig")} }
                        }
                    }
                }
            }
        }
    };

    rsx! {
        div { class: "fixed inset-0 z-[100] overflow-hidden bg-black text-white", tabindex: "0",
            onmounted: move |e| { spawn(async move { let _ = e.set_focus(true).await; }); },
            onkeydown: move |e| match e.key() {
                Key::ArrowRight => slide.set((slide() + 1).min(6)),
                Key::ArrowLeft => slide.set(slide().saturating_sub(1)),
                Key::Escape => { nav.push(Route::Home {}); }
                _ => {}
            },
            style { ".recap-in{{animation:recap-in .5s ease both}}@keyframes recap-in{{from{{opacity:0;transform:translateY(14px)}}to{{opacity:1;transform:none}}}}" }
            {body}
        }
    }
}

fn big(text: String) -> Element {
    rsx! { div { class: "text-6xl font-extrabold leading-none tracking-tight sm:text-7xl", "{text}" } }
}

fn small(text: String) -> Element {
    rsx! { p { class: "text-sm font-medium uppercase tracking-widest opacity-75", "{text}" } }
}

fn tile(value: String, label: String) -> Element {
    rsx! {
        div { class: "rounded-2xl bg-white/15 p-4 backdrop-blur",
            div { class: "text-3xl font-bold tabular-nums", "{value}" }
            div { class: "text-sm opacity-80", "{label}" }
        }
    }
}

fn cover(src: Option<String>, class: &str, round: bool) -> Element {
    rsx! { Cover { src, class: class.to_string(), round, eager: true } }
}

/// (Hintergrund, Inhalt) je Folie – Folien ohne Daten fallen weg.
fn build_slides(r: &Recap) -> Vec<(&'static str, Element)> {
    let mut s: Vec<(&'static str, Element)> = Vec::new();
    let year = r.year;

    s.push((BACKDROPS[0], rsx! {
        {small(tr("Dein Musikjahr"))}
        {big(year.to_string())}
        p { class: "text-xl opacity-90", {tr("Zeit für deinen Rückblick – was hast du gehört, was war dein Soundtrack?")} }
    }));

    let minutes = r.total_ms / 60_000;
    s.push((BACKDROPS[1], rsx! {
        {small(tr("Du hast gehört"))}
        {big(trf("{0} Minuten", &[&util::number(minutes)]))}
        p { class: "text-xl opacity-90", {trf("Das sind {0} Stunden Musik – an {1} Tagen.", &[&util::number(minutes / 60), &r.active_days])} }
        div { class: "mt-2 grid grid-cols-3 gap-3",
            {tile(util::number(r.plays), tr("Wiedergaben"))}
            {tile(util::number(r.tracks), tr("Titel"))}
            {tile(util::number(r.artists), tr("Künstler"))}
        }
    }));

    if let Some(top) = r.top_artists.first() {
        let top = top.clone();
        let rest: Vec<_> = r.top_artists.iter().skip(1).cloned().collect();
        s.push((BACKDROPS[2], rsx! {
            {small(tr("Dein Künstler des Jahres"))}
            div { class: "flex items-center gap-5",
                {cover(top.image.clone(), "size-28 sm:size-36 shadow-2xl", true)}
                div { class: "min-w-0",
                    div { class: "text-4xl font-extrabold leading-tight tracking-tight sm:text-5xl break-words", "{top.name}" }
                    p { class: "mt-1 opacity-90", {trf("{0} · {1} Wiedergaben", &[&listen_time(top.ms), &util::number(top.plays)])} }
                }
            }
            if !rest.is_empty() {
                div { class: "mt-2 flex flex-col gap-2",
                    for (i , a) in rest.iter().enumerate() {
                        div { key: "{a.name}", class: "flex items-center gap-3 rounded-xl bg-white/10 p-2.5",
                            span { class: "w-5 text-center text-sm font-semibold opacity-80", "{i + 2}" }
                            {cover(a.image.clone(), "size-10", true)}
                            span { class: "min-w-0 flex-1 truncate font-medium", "{a.name}" }
                            span { class: "text-sm opacity-80", {listen_time(a.ms)} }
                        }
                    }
                }
            }
        }));
    }

    if !r.top_tracks.is_empty() {
        let tracks: Vec<PlayableTrack> = r.top_tracks.iter().map(|t| t.track.clone()).collect();
        let rows: Vec<_> = r.top_tracks.iter().cloned().collect();
        s.push((BACKDROPS[3], rsx! {
            {small(tr("Deine Top-Songs"))}
            div { class: "flex flex-col gap-2.5",
                for (i , t) in rows.iter().enumerate() {
                    {
                        let list = tracks.clone();
                        rsx! {
                            button { key: "{t.track.key()}", class: "flex items-center gap-3 rounded-2xl bg-white/10 p-3 text-left hover:bg-white/20", onclick: move |_| player::play_now(list.clone(), i),
                                span { class: if i == 0 { "w-7 text-center text-3xl font-extrabold" } else { "w-7 text-center text-xl font-bold opacity-80" }, "{i + 1}" }
                                {cover(t.track.artwork_url(120), if i == 0 { "size-16 shadow-xl" } else { "size-12" }, false)}
                                div { class: "min-w-0 flex-1",
                                    div { class: if i == 0 { "truncate text-lg font-bold" } else { "truncate font-semibold" }, "{t.track.title()}" }
                                    div { class: "truncate text-sm opacity-80", "{t.track.artist()}" }
                                }
                                span { class: "shrink-0 text-sm tabular-nums opacity-80", {trf("{0}×", &[&t.plays])} }
                            }
                        }
                    }
                }
            }
        }));
    }

    if !r.top_genres.is_empty() {
        let g = r.top_genres.clone();
        s.push((BACKDROPS[4], rsx! {
            {small(tr("Dein Sound"))}
            {big(g[0].name.clone())}
            p { class: "text-xl opacity-90", {tr("war dein Genre des Jahres.")} }
            if g.len() > 1 {
                div { class: "mt-2 flex flex-wrap gap-2",
                    for e in g.iter().skip(1) {
                        span { key: "{e.name}", class: "rounded-full bg-white/15 px-4 py-2 font-medium", "{e.name}" }
                    }
                }
            }
        }));
    }

    {
        let max = r.by_month.iter().copied().max().unwrap_or(0).max(1);
        let best = r.by_month.iter().enumerate().max_by_key(|(_, v)| **v).map(|(i, _)| i).unwrap_or(0);
        let months = r.by_month.clone();
        let peak = r.peak_hour.map(peak_label);
        let day = r.busiest_day.clone();
        let streak = r.longest_streak;
        s.push((BACKDROPS[5], rsx! {
            {small(tr("Deine Hörgewohnheiten"))}
            {big(tr(MONTHS[best]))}
            p { class: "text-xl opacity-90", {tr("war dein musikalischster Monat.")} }
            div { class: "flex h-28 items-end gap-1.5",
                for (i , v) in months.iter().copied().enumerate() {
                    div { key: "{i}", class: "flex h-full flex-1 flex-col justify-end", title: "{tr(MONTHS[i])}: {listen_time(v)}",
                        div { class: if i == best { "w-full rounded-t-md bg-white" } else { "w-full rounded-t-md bg-white/40" }, style: format!("height: {}%", if v == 0 { 2.0 } else { (v as f64 / max as f64 * 100.0).max(4.0) }) }
                    }
                }
            }
            div { class: "-mt-3 flex gap-1.5",
                for i in 0..12 {
                    span { key: "{i}", class: "flex-1 text-center text-[10px] opacity-70", {tr(MONTHS[i]).chars().take(1).collect::<String>()} }
                }
            }
            div { class: "grid grid-cols-2 gap-3",
                if let Some((title, sub)) = peak {
                    div { class: "col-span-2 rounded-2xl bg-white/15 p-4", div { class: "text-2xl font-bold", "{title}" } div { class: "text-sm opacity-80", "{sub}" } }
                }
                if let Some(d) = day {
                    {tile(util::date(d.start + tz_offset() * 60), trf("Stärkster Tag · {0}", &[&listen_time(d.ms)]))}
                }
                {tile(trf("{0} Tage", &[&streak]), tr("Längste Serie am Stück"))}
            }
        }));
    }

    {
        let tracks: Vec<PlayableTrack> = r.top_tracks.iter().map(|t| t.track.clone()).collect();
        s.push((BACKDROPS[6], rsx! {
            {small(tr("Das war"))}
            {big(year.to_string())}
            p { class: "text-xl opacity-90", {tr("Danke fürs Zuhören. Auf ein neues Musikjahr!")} }
            if !tracks.is_empty() {
                button { class: "flex items-center justify-center gap-2 rounded-full bg-white px-6 py-3 font-semibold text-black", onclick: move |_| player::play_now(tracks.clone(), 0),
                    icons::Play { class: "size-5 fill-current" } {tr("Top-Songs abspielen")}
                }
            }
        }));
    }
    s
}
