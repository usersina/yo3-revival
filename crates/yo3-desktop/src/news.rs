//! Singleplayer's Information panel: the project's news, written in Markdown in `deploy/news.md`, signed by CI with the
//! official server list's key (under its own label, so a signed list can never pass as news, nor news as a list) and
//! published on the repository's `news` branch. The launcher fetches it, keeps the last good copy for starts offline,
//! and falls back to the lines it was built with.
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, ensure};
use base64::Engine;
use serde::{Deserialize, Serialize};
use yo3_tunnel::News;

/// Where the signed news is published: the `news` branch, which CI rewrites from `deploy/news.md` on `main`.
pub const NEWS_URL: &str = "https://raw.githubusercontent.com/usersina/yo3-revival/news/news.json";
/// The largest news file the launcher reads.
const MAX_NEWS: usize = 64 * 1024;
/// What is signed before the news' text: the label that keeps a news signature from being any other document's.
const LABEL: &[u8] = b"yo3-revival news\n";

/// The news as signed: a version (higher with each publication: an older file never replaces a newer one) and the
/// entries, each a title and a Markdown body ([`yo3_tunnel::news`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewsFile {
    pub version: u64,
    pub entries: Vec<News>,
}

/// The news as published: its exact JSON text and the signature over the label and those bytes.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Signed { news: String, signature: String }

/// The news the launcher was built with (`deploy/news.md` at build time): shown until news has been fetched once, and
/// whenever none can be read. Should that file ever have no entry the launcher accepts, one plain line stands in, so
/// the panel is never empty.
pub fn built_in() -> Vec<News> {
    let news = yo3_tunnel::news::entries(include_str!("../../../deploy/news.md"));
    if yo3_tunnel::news::check(&news).is_ok() { news } else { last_resort() }
}

fn last_resort() -> Vec<News> {
    vec![News { title: "YO3 Revival".into(), body: "Press **Play** to duel. News will be back soon.".into() }]
}

/// The published file for `news`, signed with the PKCS#8 key `key` (the official list's).
pub fn sign_news(news: &NewsFile, key: &[u8]) -> anyhow::Result<String> {
    yo3_tunnel::news::check(&news.entries).map_err(anyhow::Error::msg)?;
    let pair = ring::signature::Ed25519KeyPair::from_pkcs8(key).map_err(|_| anyhow::anyhow!("not an ed25519 PKCS#8 key"))?;
    let text = serde_json::to_string(news)?;
    let signature = base64::engine::general_purpose::STANDARD.encode(pair.sign(&[LABEL, text.as_bytes()].concat()).as_ref());
    Ok(serde_json::to_string_pretty(&Signed { news: text, signature })?)
}

/// The news in `file`, if one of `keys` (hex public keys) signed exactly its text under the news label.
pub fn verify_news(file: &[u8], keys: &[&str]) -> anyhow::Result<NewsFile> {
    ensure!(file.len() <= MAX_NEWS, "the news file is too large");
    let signed: Signed = serde_json::from_slice(file).context("the news file is not signed news")?;
    let signature = base64::engine::general_purpose::STANDARD.decode(&signed.signature).context("the news' signature is malformed")?;
    let message = [LABEL, signed.news.as_bytes()].concat();
    let good = keys.iter().filter_map(|k| crate::multiplayer::unhex(k)).any(|key| {
        ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, key).verify(&message, &signature).is_ok()
    });
    ensure!(good, "the news' signature doesn't match: it was changed, or signed with a key this launcher doesn't know");
    let news: NewsFile = serde_json::from_str(&signed.news).context("the signed news is malformed")?;
    yo3_tunnel::news::check(&news.entries).map_err(anyhow::Error::msg)?;
    Ok(news)
}

/// The keys news may be signed with: the official list's, and in a development build `YO3_NEWS_FAKE_KEY` (hex) too.
fn keys() -> Vec<String> {
    let mut keys: Vec<String> = crate::multiplayer::OFFICIAL_LIST_KEYS.iter().map(|k| k.to_string()).collect();
    if cfg!(debug_assertions) && let Ok(fake) = std::env::var("YO3_NEWS_FAKE_KEY") { keys.push(fake) }
    keys
}

/// The project's news: fetched and checked, else the last good copy from the cache under `root`, else [`built_in`].
/// A development build reads `YO3_NEWS_FAKE_FILE` (a signed file) instead of fetching.
pub async fn latest(root: &Path) -> Vec<News> {
    let keys = keys();
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    let fetched = async {
        match std::env::var("YO3_NEWS_FAKE_FILE").ok().filter(|_| cfg!(debug_assertions)) {
            Some(path) => std::fs::read(&path).with_context(|| path.clone()),
            None => {
                let client = crate::github_http::builder().https_only(true).timeout(Duration::from_secs(10)).build()?;
                Ok(client.get(NEWS_URL).send().await?.error_for_status()?.bytes().await?.to_vec())
            }
        }
    }.await;
    choose(root, fetched, &keys)
}

/// What [`latest`] shows, given what was fetched: a good file at least as new as the cached one (and cached in its
/// place), else the cached copy, else [`built_in`].
fn choose(root: &Path, fetched: anyhow::Result<Vec<u8>>, keys: &[&str]) -> Vec<News> {
    let cache = root.join("news.json");
    let cached = std::fs::read(&cache).ok().and_then(|bytes| verify_news(&bytes, keys).ok());
    let fetched = fetched.and_then(|bytes| verify_news(&bytes, keys).map(|news| (bytes, news)));
    match (fetched, cached) {
        (Ok((bytes, news)), cached) if cached.as_ref().is_none_or(|c| news.version >= c.version) => {
            let _ = crate::private_write(&cache, &bytes, true);
            news.entries
        }
        (_, Some(cached)) => cached.entries,
        (_, None) => built_in(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(version: u64, title: &str) -> NewsFile { NewsFile { version, entries: vec![News { title: title.into(), body: "**Hi**".into() }] } }

    #[test]
    fn signed_news_is_read_only_with_its_key_and_its_label() {
        let (private, public) = crate::multiplayer::new_list_key().unwrap();
        let signed = sign_news(&file(3, "Beta"), &private).unwrap();
        assert_eq!(verify_news(signed.as_bytes(), &[&public]).unwrap(), file(3, "Beta"));
        let (_, other) = crate::multiplayer::new_list_key().unwrap();
        assert!(verify_news(signed.as_bytes(), &[&other]).is_err(), "another key");
        let changed = signed.replace("Beta", "Free");
        assert!(verify_news(changed.as_bytes(), &[&public]).is_err(), "changed after signing");
        // A server list signed with the same key is not news, and news is not a server list.
        let list = crate::multiplayer::ServerList { version: 1, servers: vec![] };
        let signed_list = crate::multiplayer::sign_list(&list, &private).unwrap();
        assert!(verify_news(signed_list.as_bytes(), &[&public]).is_err());
        assert!(crate::multiplayer::verify_list(signed.as_bytes(), &[&public]).is_err());
        assert!(sign_news(&NewsFile { version: 1, entries: vec![] }, &private).is_err(), "the game needs one entry");
        assert!(yo3_tunnel::news::check(&built_in()).is_ok() && built_in() != last_resort(), "deploy/news.md is a news file the launcher accepts");
        assert!(yo3_tunnel::news::check(&last_resort()).is_ok());
    }

    #[test]
    fn the_cache_keeps_the_newest_and_the_built_in_lines_stand_in_for_none() {
        let root = std::env::temp_dir().join(format!("yo3-news-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let (private, public) = crate::multiplayer::new_list_key().unwrap();
        let keys = [public.as_str()];
        let signed = |version, title| Ok(sign_news(&file(version, title), &private).unwrap().into_bytes());
        assert_eq!(choose(&root, Err(anyhow::anyhow!("offline")), &keys), built_in(), "nothing fetched, nothing cached");
        assert_eq!(choose(&root, signed(5, "New"), &keys)[0].title, "New");
        assert_eq!(choose(&root, signed(4, "Older"), &keys)[0].title, "New", "an older file never replaces the cached newer one");
        assert_eq!(choose(&root, Ok(b"not news".to_vec()), &keys)[0].title, "New", "a broken file: the last good copy");
        assert_eq!(choose(&root, Err(anyhow::anyhow!("offline")), &keys)[0].title, "New", "offline: the last good copy");
        let (other, _) = crate::multiplayer::new_list_key().unwrap();
        assert_eq!(choose(&root, Ok(sign_news(&file(9, "Forged"), &other).unwrap().into_bytes()), &keys)[0].title, "New", "another key: ignored");
        let _ = std::fs::remove_dir_all(&root);
    }
}
