use std::sync::Arc;

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct AlbumPhoto {
    pub title: String,
    pub thumb: String,
    pub large: String,
}

#[get("/api/album/:id")]
pub async fn get_album(id: String) -> Result<Arc<[AlbumPhoto]>, ServerFnError> {
    server::get_album(id).await
}

#[cfg(feature = "server")]
mod server {
    use std::{
        env::{self, VarError},
        error::Error,
        fmt::Display,
        sync::{Arc, LazyLock},
        time::{Duration, Instant},
    };

    use reqwest::Client;

    use super::*;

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
        id: String,
        title: String,
        url_t: String,
        url_m: Option<String>,
        url_l: Option<String>,
        url_k: Option<String>,
    }

    static FLICKR_API_CONFIG: LazyLock<Result<(String, String), VarError>> =
        LazyLock::new(|| Ok((env::var("FLICKR_API_NSID")?, env::var("FLICKR_API_KEY")?)));

    fn get_flickr() -> Result<(&'static str, &'static str), VarError> {
        let (user, key) = FLICKR_API_CONFIG.as_ref().map_err(VarError::clone)?;
        Ok((user, key))
    }

    pub async fn get_album(id: String) -> Result<Arc<[AlbumPhoto]>, ServerFnError> {
        let client = Client::new();
        let mut out = Vec::new();
        let (mut page, mut pages) = (1u32, 1u32);

        while page <= pages {
            let set = fetch_album_page(&client, &id, page).await?;
            pages = set.pages;

            out.extend(set.photo.into_iter().map(|p| {
                let thumb = p.url_m.unwrap_or(p.url_t);
                AlbumPhoto {
                    title: p.title,
                    large: p.url_k.or(p.url_l).unwrap_or_else(|| thumb.clone()),
                    thumb,
                }
            }));
            page += 1;
        }
        Ok(Arc::from(out))
    }

    async fn fetch_album_page(
        client: &Client,
        id: &str,
        page: u32,
    ) -> Result<Photoset, ServerFnError> {
        let (user_id, key) = get_flickr().map_err(|e| ServerFnError::new(e.to_string()))?;
        let resp: Resp = client
            .get("https://api.flickr.com/services/rest/")
            .query(&[
                ("method", "flickr.photosets.getPhotos"),
                ("api_key", key),
                ("photoset_id", id),
                ("user_id", user_id),
                ("extras", "url_t,url_m,url_l,url_k"),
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
