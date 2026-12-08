//! The publishing side of the official server list (#30): make a signing key, sign a list, check a signed file.
//!
//! ```text
//! yo3-server-list keygen KEY            a new ed25519 key in KEY (keep it private, off the repository);
//!                                       prints the public key for multiplayer::OFFICIAL_LIST_KEYS
//! yo3-server-list sign LIST KEY OUT     LIST is {"version": N, "servers": [{name, address, identities, ...}]}
//! yo3-server-list verify FILE PUBLIC... checks FILE against one or more public keys (hex)
//! yo3-server-list sign-news MD KEY OUT [VERSION]
//!                                       MD is the news in Markdown (`deploy/news.md`: a `## ` heading per entry);
//!                                       VERSION defaults to the time now in seconds, so each publication is newer
//! yo3-server-list verify-news FILE PUBLIC...
//! ```
use std::path::Path;

use anyhow::{Context, bail};
use yo3_desktop::multiplayer::{ServerList, new_list_key, sign_list, verify_list};
use yo3_desktop::news::{NewsFile, sign_news, verify_news};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["keygen", key] => {
            let (private, public) = new_list_key()?;
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
            std::io::Write::write_all(&mut options.open(key).with_context(|| format!("{key} (it must not exist yet)"))?, &private)?;
            println!("{public}");
        }
        ["sign", list, key, out] => {
            let list: ServerList = serde_json::from_slice(&std::fs::read(list)?).context("the list")?;
            let signed = sign_list(&list, &std::fs::read(key)?)?;
            std::fs::write(out, &signed)?;
            println!("signed {} server(s), version {}, into {out}", list.servers.len(), list.version);
        }
        ["verify", file, keys @ ..] if !keys.is_empty() => {
            let list = verify_list(&std::fs::read(Path::new(file))?, keys)?;
            for server in &list.servers { println!("{}\t{}\t{}", server.name, server.address, server.identities.join(",")) }
            println!("version {}: the signature is good", list.version);
        }
        ["sign-news", md, key, out, version @ ..] if version.len() <= 1 => {
            let entries = yo3_tunnel::news::entries(&std::fs::read_to_string(md).with_context(|| md.to_string())?);
            let version = match version.first() {
                Some(v) => v.parse().context("VERSION is a whole number")?,
                None => std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs(),
            };
            let news = NewsFile { version, entries };
            std::fs::write(out, sign_news(&news, &std::fs::read(key)?).with_context(|| format!("the news in {md}"))?)?;
            println!("signed {} news entr{}, version {version}, into {out}", news.entries.len(), if news.entries.len() == 1 { "y" } else { "ies" });
        }
        ["verify-news", file, keys @ ..] if !keys.is_empty() => {
            let news = verify_news(&std::fs::read(Path::new(file))?, keys)?;
            for entry in &news.entries { println!("## {}\n{}\n", entry.title, entry.body) }
            println!("version {}: the signature is good", news.version);
        }
        _ => bail!("usage: yo3-server-list keygen KEY | sign LIST KEY OUT | verify FILE PUBLIC... | sign-news MD KEY OUT [VERSION] | verify-news FILE PUBLIC..."),
    }
    Ok(())
}
