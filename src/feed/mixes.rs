//! Mixe: zehn Listen, die aus dem Hörverhalten entstehen.
//!
//! **Fünf nach deinem Geschmack** (Dein Mix, Deine Künstler, Wiederentdecken, Neu für dich,
//! Deine Favoriten) – standardmässig an. **Fünf wechselnde Richtungen** (Phonk, Lo-Fi,
//! Synthwave …) mit neuen Titeln von YouTube Music, die du noch nicht kennst – standardmässig
//! aus, jede lässt sich einzeln einschalten. Welche fünf Richtungen es gibt, hängt von deinen
//! Genres ab (was du hörst, kommt eher dran) und wechselt jede Woche.

use super::*;
use nrzmusic_types::{Mix, MixInfo, MixKind};
use rand::seq::SliceRandom;

const GENRE_TTL: Duration = Duration::from_secs(6 * 3600);

/// (Kennung, Name, YouTube-Suche, Stichwörter in Genre-Namen, die dazu passen)
const GENRES: &[(&str, &str, &str, &[&str])] = &[
    ("phonk", "Phonk", "phonk", &["phonk", "drift", "memphis"]),
    ("lofi", "Lo-Fi", "lofi hip hop", &["lo-fi", "lofi", "chill"]),
    ("synthwave", "Synthwave", "synthwave", &["synth", "retro", "wave", "electronic"]),
    ("deephouse", "Deep House", "deep house", &["house", "dance", "electronic"]),
    ("hiphop", "Hip-Hop", "hip hop", &["hip", "rap", "trap"]),
    ("indie", "Indie", "indie", &["indie", "alternative"]),
    ("rock", "Rock", "rock classics", &["rock", "grunge", "punk"]),
    ("pop", "Pop", "pop hits", &["pop"]),
    ("dnb", "Drum & Bass", "drum and bass", &["drum", "bass", "jungle", "electronic"]),
    ("techno", "Techno", "techno", &["techno", "trance", "electronic"]),
    ("jazz", "Jazz", "jazz", &["jazz", "blues", "soul", "swing"]),
    ("rnb", "R&B", "r&b", &["r&b", "soul", "rnb"]),
    ("metal", "Metal", "metal", &["metal", "hard", "core"]),
    ("latin", "Latin", "reggaeton latin", &["latin", "reggae", "salsa"]),
    ("afro", "Afrobeats", "afrobeats", &["afro", "dancehall"]),
    ("classical", "Klassik", "classical piano", &["classical", "piano", "klassik", "soundtrack"]),
    ("country", "Country", "country", &["country", "folk", "americana"]),
    ("kpop", "K-Pop", "k-pop", &["k-pop", "kpop", "korean"]),
];

const TASTE: &[(&str, &str, &str)] = &[
    ("daily", "Dein Mix", "Für dich und deine Favoriten im Wechsel"),
    ("artists", "Deine Künstler", "Songs der Künstler, die du am meisten hörst"),
    ("rediscover", "Wiederentdecken", "Lieblingstitel, die du lange nicht gehört hast"),
    ("fresh", "Neu für dich", "Neue Songs, die zu dem passen, was du hörst"),
    ("favorites", "Deine Favoriten", "Deine Likes, gemischt"),
];

/// Stabiler Zufall 0…1 aus Text (damit die Richtungen innerhalb einer Woche gleich bleiben).
fn noise(s: &str) -> f64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    (h >> 11) as f64 / (1u64 << 53) as f64
}

impl Feed {
    /// Die fünf Richtungen dieser Woche für ein Konto.
    async fn week_genres(&self, uid: i64) -> AppResult<Vec<&'static (&'static str, &'static str, &'static str, &'static [&'static str])>> {
        let weights = listens::genre_weights(self.pool(), uid).await?;
        let week = now() / (7 * 86_400);
        let mut scored: Vec<(f64, &'static (&str, &str, &str, &[&str]))> = GENRES
            .iter()
            .map(|g| {
                let ms: i64 = weights
                    .iter()
                    .filter(|(name, _)| g.3.iter().any(|k| name.contains(k)))
                    .map(|(_, ms)| *ms)
                    .sum();
                let affinity = (1.0 + ms as f64 / 60_000.0).ln() / 8.0;
                (affinity.min(1.0) * 1.4 + noise(&format!("{uid}:{week}:{}", g.0)), g)
            })
            .collect();
        scored.sort_by(|a, b| b.0.total_cmp(&a.0));
        Ok(scored.into_iter().take(5).map(|(_, g)| g).collect())
    }

    /// Alle zehn Mixe mit Schalter.
    pub async fn mix_list(&self, uid: i64) -> AppResult<Vec<MixInfo>> {
        let on = listens::mix_flags(self.pool(), uid).await?;
        let mut out: Vec<MixInfo> = TASTE
            .iter()
            .map(|(id, title, desc)| MixInfo {
                id: id.to_string(),
                title: title.to_string(),
                description: desc.to_string(),
                kind: MixKind::Taste,
                enabled: on.get(*id).copied().unwrap_or(true),
            })
            .collect();
        for g in self.week_genres(uid).await? {
            let id = format!("g-{}", g.0);
            out.push(MixInfo {
                enabled: on.get(&id).copied().unwrap_or(false),
                id,
                title: g.1.to_string(),
                description: "Neue Titel aus dieser Richtung – passend zu deinem Geschmack".to_string(),
                kind: MixKind::Random,
            });
        }
        Ok(out)
    }

    /// Ein Mix mit Titeln (`None`: gibt es nicht).
    pub async fn mix(&self, uid: i64, id: &str, youtube: bool) -> AppResult<Option<Mix>> {
        let Some(info) = self.mix_list(uid).await?.into_iter().find(|m| m.id == id) else {
            return Ok(None);
        };
        let tracks = match info.kind {
            MixKind::Random => {
                let genre = GENRES.iter().find(|g| format!("g-{}", g.0) == id);
                match genre {
                    Some(g) if youtube => self.genre_tracks(uid, g.0, g.2).await?,
                    _ => Vec::new(),
                }
            }
            MixKind::Taste => self.taste_mix(uid, id, youtube).await?,
        };
        Ok(Some(Mix { info, tracks }))
    }

    async fn taste_mix(&self, uid: i64, id: &str, youtube: bool) -> AppResult<Vec<PlayableTrack>> {
        let pool = self.pool();
        let favorites = || async {
            let favs = listens::favorites(pool, uid).await?;
            let keys: Vec<String> = favs.into_iter().map(|f| f.0).collect();
            let mut list: Vec<PlayableTrack> = playable::resolve_present(pool, keys).await?.into_iter().map(|(_, t)| t).collect();
            list.shuffle(&mut rand::thread_rng());
            AppResult::Ok(list)
        };
        let mut out: Vec<PlayableTrack> = match id {
            "daily" => {
                let feed: Vec<PlayableTrack> =
                    self.page(uid, &[], 20, youtube).await?.items.into_iter().map(|i| i.track).collect();
                let favs = favorites().await?;
                let (mut a, mut b) = (feed.into_iter(), favs.into_iter());
                let mut out = Vec::new();
                loop {
                    let (x, y) = (a.next(), b.next());
                    if x.is_none() && y.is_none() {
                        break;
                    }
                    out.extend(x);
                    out.extend(y);
                }
                out
            }
            "favorites" => favorites().await?,
            "artists" => {
                let taste = self.taste(uid).await?;
                let mut arts: Vec<&(f64, String, Option<String>)> = taste.artist.values().filter(|a| a.0 > 0.3).collect();
                arts.sort_by(|x, y| y.0.total_cmp(&x.0));
                let top: Vec<(String, Option<String>)> = arts.into_iter().take(6).map(|a| (a.1.clone(), a.2.clone())).collect();
                let names: Vec<String> = top.iter().map(|a| a.0.clone()).collect();
                let ids = listens::local_by_artists(pool, &names, 14).await?;
                let locals = library::get_many(pool, &ids).await?;
                let mut out: Vec<PlayableTrack> =
                    ids.iter().filter_map(|i| locals.get(i).cloned().map(PlayableTrack::Local)).collect();
                if youtube {
                    let lists = futures::future::join_all(top.iter().map(|(n, id)| self.artist_songs(n, id.as_deref()))).await;
                    out.extend(lists.into_iter().flat_map(|l| l.into_iter().take(5)).map(PlayableTrack::Youtube));
                }
                out
            }
            "rediscover" => {
                let taste = self.taste(uid).await?;
                let mut old: Vec<(&String, f64)> = taste
                    .track
                    .iter()
                    .filter(|(k, w)| {
                        **w > 0.15
                            && taste.known.contains_key(*k)
                            && !taste.disliked.contains(*k)
                            && taste.last_heard.get(*k).is_none_or(|t| now() - t > 14 * 86_400)
                    })
                    .map(|(k, w)| (k, *w))
                    .collect();
                old.sort_by(|a, b| b.1.total_cmp(&a.1));
                old.into_iter().take(40).filter_map(|(k, _)| taste.known.get(k).cloned()).collect()
            }
            "fresh" if youtube => {
                let taste = self.taste(uid).await?;
                let seeds: Vec<PlayableTrack> = {
                    let mut rng = rand::thread_rng();
                    let mut liked: Vec<(String, f64)> = taste
                        .track
                        .iter()
                        .filter(|(k, w)| **w > 0.15 && taste.known.contains_key(*k) && !taste.disliked.contains(*k))
                        .map(|(k, w)| (k.clone(), *w))
                        .collect();
                    liked.sort_by(|a, b| b.1.total_cmp(&a.1));
                    weighted_pick(&liked[..liked.len().min(40)], 4, &mut rng)
                        .iter()
                        .filter_map(|k| taste.known.get(k).cloned())
                        .collect()
                };
                let lists = futures::future::join_all(seeds.iter().map(|t| async move {
                    match self.video_for(t).await {
                        Some(v) => self.radio(&v).await,
                        None => Vec::new(),
                    }
                }))
                .await;
                lists
                    .into_iter()
                    .flat_map(|l| l.into_iter().take(14))
                    .map(PlayableTrack::Youtube)
                    .filter(|t| !taste.known.contains_key(&t.key()) && !taste.disliked.contains(&t.key()))
                    .collect()
            }
            _ => Vec::new(),
        };
        let mut seen = HashSet::new();
        out.retain(|t| seen.insert(t.key()));
        if id != "rediscover" || out.len() > 30 {
            out.shuffle(&mut rand::thread_rng());
        }
        out.truncate(30);
        Ok(out)
    }

    /// Neue Titel einer Richtung: YouTube-Suche, dazu Radio zu einem Treffer; was du
    /// schon kennst (gehört, geliked), bleibt draussen.
    async fn genre_tracks(&self, uid: i64, id: &str, query: &str) -> AppResult<Vec<PlayableTrack>> {
        let cached = self
            .inner
            .genre
            .lock()
            .unwrap()
            .get(id)
            .filter(|(at, _)| at.elapsed() < GENRE_TTL)
            .map(|(_, l)| l.clone());
        let list = match cached {
            Some(l) => l,
            None => {
                let mut list: Vec<YtTrack> = match self.inner.yt.search(query, Some(SearchFilter::Songs)).await {
                    Ok(r) => r.songs,
                    Err(e) => {
                        tracing::debug!("Mix {id}: Suche fehlgeschlagen: {e}");
                        Vec::new()
                    }
                };
                if let Some(v) = list.first().map(|t| t.video_id.clone()) {
                    list.extend(self.radio(&v).await);
                }
                self.inner.genre.lock().unwrap().insert(id.to_string(), (Instant::now(), list.clone()));
                list
            }
        };
        let taste = self.taste(uid).await?;
        let mut seen = HashSet::new();
        let mut out: Vec<PlayableTrack> = list
            .into_iter()
            .map(PlayableTrack::Youtube)
            .filter(|t| {
                let k = t.key();
                !taste.known.contains_key(&k) && !taste.disliked.contains(&k) && seen.insert(k)
            })
            .collect();
        out.shuffle(&mut rand::thread_rng());
        out.truncate(30);
        Ok(out)
    }
}
