use std::{
    fmt::{self, Display},
    hash::Hash,
    sync::Arc,
};

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct AlbumPhoto {
    pub title: String,
    pub thumb: String,
    pub large: String,
    /// Mida en píxels de la miniatura (`thumb`); el collage la fa servir per
    /// saber si la foto és horitzontal, vertical o panoràmica abans que es
    /// carregui. `0` si no es coneix: es tracta com una foto horitzontal normal.
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FlickrAlbum {
    Meme2026,
}

#[get("/api/album/:album")]
pub async fn get_album(album: FlickrAlbum) -> Result<Arc<[AlbumPhoto]>, ServerFnError> {
    use std::{
        sync::OnceLock,
        time::{Duration, Instant},
    };

    use quick_cache::sync::{Cache, EntryAction, EntryResult};

    static CACHE: OnceLock<Cache<FlickrAlbum, (Instant, Arc<[AlbumPhoto]>)>> = OnceLock::new();
    const TTL: Duration = Duration::from_secs(12 * 3600);

    let res = CACHE
        .get_or_init(|| Cache::new(4))
        .entry_async(&album, |_key, (created, photo)| {
            if created.elapsed() < TTL {
                EntryAction::Retain(photo.clone())
            } else {
                EntryAction::ReplaceWithGuard
            }
        })
        .await;

    match res {
        EntryResult::Retained(album) => Ok(album),
        EntryResult::Replaced(guard, _) | EntryResult::Vacant(guard) => {
            let album = server::get_album(album).await?;
            let _ = guard.insert((Instant::now(), album.clone()));
            Ok(album)
        }
        EntryResult::Removed(..) | EntryResult::Timeout => unreachable!(),
    }
}

#[cfg(feature = "server")]
mod server {
    use std::{
        env::{self, VarError},
        sync::{Arc, LazyLock},
    };

    use reqwest::Client;
    use serde::Deserializer;

    use super::*;

    impl FlickrAlbum {
        fn as_id(&self) -> &'static str {
            match self {
                Self::Meme2026 => "72177720332951933",
            }
        }
    }

    #[derive(Deserialize)]
    struct Resp {
        stat: String,
        message: Option<String>,
        photoset: Option<Photoset>,
    }

    #[derive(Deserialize)]
    struct Photoset {
        pages: u32,
        photo: Vec<Photo>,
    }

    #[derive(Deserialize)]
    struct Photo {
        title: String,
        url_t: String,
        url_m: Option<String>,
        url_l: Option<String>,
        url_k: Option<String>,
        #[serde(default, deserialize_with = "lenient_u32")]
        width_t: Option<u32>,
        #[serde(default, deserialize_with = "lenient_u32")]
        height_t: Option<u32>,
        #[serde(default, deserialize_with = "lenient_u32")]
        width_m: Option<u32>,
        #[serde(default, deserialize_with = "lenient_u32")]
        height_m: Option<u32>,
    }

    /// Flickr torna les mides com a nombre o com a text segons l'endpoint i la
    /// versió de l'API; s'accepten les dues formes (i s'ignora el que no sigui
    /// un enter).
    fn lenient_u32<'de, D: Deserializer<'de>>(de: D) -> Result<Option<u32>, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Number {
            Int(u32),
            Text(String),
        }

        Ok(match Option::<Number>::deserialize(de)? {
            Some(Number::Int(n)) => Some(n),
            Some(Number::Text(s)) => s.trim().parse().ok(),
            None => None,
        })
    }

    const FLICK_API_NSID: &str = "199676282@N08";
    static FLICKR_API_KEY: LazyLock<Result<String, VarError>> =
        LazyLock::new(|| env::var("FLICKR_API_KEY"));

    fn get_flickr() -> Result<(&'static str, &'static str), VarError> {
        let key = FLICKR_API_KEY.as_ref().map_err(VarError::clone)?;
        Ok((FLICK_API_NSID, key))
    }

    pub async fn get_album(album: FlickrAlbum) -> Result<Arc<[AlbumPhoto]>, ServerFnError> {
        let client = Client::new();
        let mut out = Vec::new();
        let (mut page, mut pages) = (1u32, 1u32);

        while page <= pages {
            let set = fetch_album_page(&client, album, page).await?;
            pages = set.pages;

            out.extend(set.photo.into_iter().map(|p| {
                // La mida ha de ser la de la miniatura que es dibuixa.
                let (width, height) = if p.url_m.is_some() {
                    (p.width_m, p.height_m)
                } else {
                    (p.width_t, p.height_t)
                };
                let thumb = p.url_m.unwrap_or(p.url_t);
                AlbumPhoto {
                    title: p.title,
                    large: p.url_k.or(p.url_l).unwrap_or_else(|| thumb.clone()),
                    thumb,
                    width: width.unwrap_or(0),
                    height: height.unwrap_or(0),
                }
            }));
            page += 1;
        }
        Ok(Arc::from(out))
    }

    async fn fetch_album_page(
        client: &Client,
        album: FlickrAlbum,
        page: u32,
    ) -> Result<Photoset, ServerFnError> {
        let (user_id, key) = get_flickr().map_err(|e| ServerFnError::new(e.to_string()))?;
        let resp: Resp = client
            .get("https://api.flickr.com/services/rest/")
            .query(&[
                ("method", "flickr.photosets.getPhotos"),
                ("api_key", key),
                ("photoset_id", album.as_id()),
                ("user_id", user_id),
                (
                    "extras",
                    "url_t,url_m,url_l,url_k,width_t,height_t,width_m,height_m",
                ),
                ("per_page", "500"),
                ("page", &page.to_string()),
                ("format", "json"),
                ("nojsoncallback", "1"),
            ])
            .send()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?
            .json()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        if resp.stat != "ok" {
            return Err(ServerFnError::new(
                resp.message.unwrap_or_else(|| "Flickr error".into()),
            ));
        }
        resp.photoset
            .ok_or_else(|| ServerFnError::new("missing photoset"))
    }
}

impl Display for FlickrAlbum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        <Self as fmt::Debug>::fmt(self, f)
    }
}
