//! Open to friends (#37, #111), like a game's "Open to LAN": your own Singleplayer server, its data and your account,
//! also listening on every interface (or the one you chose) for friends, who make password accounts with invite codes.
//! Your own player stays the owner and admin (a player on this PC is one). It stays open while the launcher runs.
//! Friends get an invite link that carries the address and the server's identity (`multiplayer::invite_link`).
use std::net::IpAddr;
use anyhow::{Context, ensure};
use serde_json::Value;
use yo3_server::api::{self, Op};
use crate::{Backend, Settings, multiplayer::{self, Server}};

/// The hosted server's name when the host gave none.
pub const DEFAULT_NAME: &str = "Friends' server";
/// A hosted server, as friends and the host see it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hosted {
    /// The server in friends' lists: the address to share and the identity.
    pub server: Server,
    /// The invite link friends paste under Multiplayer, ⋯, Add a server.
    pub link: String,
    /// Whether the address is this PC's network address (friends on the same network only), not one the host typed.
    pub local_network: bool,
}

/// The hosted server's state, for the host.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Activity { pub online: usize, pub players: Vec<String> }

/// The address friends dial, without the port: the one the host typed, else the address the server listens on when
/// the host chose one, else this PC's network address.
pub fn share_host(settings: &Settings) -> Option<(String, bool)> {
    if !settings.host_share.trim().is_empty() { return Some((settings.host_share.trim().to_string(), false)) }
    if let Ok(ip) = listen_address(settings) && !ip.is_unspecified() { return Some((ip.to_string(), true)) }
    lan_address().map(|ip| (ip.to_string(), true))
}

/// What the host can listen on: every interface (the first, the default) or one of this PC's addresses, the likely
/// ones first (a home network's, then a VPN's). Loopback addresses and the bridges of containers and virtual machines
/// are left out: friends can't reach them.
pub fn listen_choices() -> Vec<crate::network::BindAddress> {
    const BRIDGES: [&str; 9] = ["br-", "docker", "veth", "virbr", "cni", "podman", "lxcbr", "flannel", "vEthernet (WSL"];
    let all = crate::network::bindings().unwrap_or_else(|_| crate::network::defaults());
    let mut choices: Vec<_> = all.into_iter().filter(|b| !b.address.is_loopback())
        .filter(|b| b.interface_id.is_none() || !BRIDGES.iter().any(|p| b.label.starts_with(p))).collect();
    choices.sort_by_key(|b| (listen_rank(b.address), b.label.clone()));
    choices
}

/// Where an address goes in the list: every IPv4 interface, a home network, other private networks, a VPN's shared
/// range (100.64.0.0/10, as NetBird and Tailscale), the rest of IPv4, then IPv6.
fn listen_rank(ip: IpAddr) -> u8 {
    match ip {
        IpAddr::V4(v4) if v4.is_unspecified() => 0,
        IpAddr::V4(v4) if v4.octets()[..2] == [192, 168] => 1,
        IpAddr::V4(v4) if v4.octets()[0] == 10 => 2,
        IpAddr::V4(v4) if v4.octets()[0] == 100 && (64..128).contains(&v4.octets()[1]) => 3,
        IpAddr::V4(v4) if v4.is_private() => 4,
        IpAddr::V4(_) => 5,
        IpAddr::V6(v6) if v6.is_unspecified() => 6,
        IpAddr::V6(_) => 7,
    }
}

/// The address your server listens on while open to friends: the host's choice, its interface's current address.
pub fn listen_address(settings: &Settings) -> anyhow::Result<IpAddr> {
    let chosen = if settings.host_bind.trim().is_empty() { "0.0.0.0" } else { settings.host_bind.trim() };
    if chosen.parse::<IpAddr>().is_ok_and(|ip| ip.is_unspecified()) { return Ok(chosen.parse()?) }
    crate::network::resolve(chosen, settings.host_bind_interface.as_deref(), &listen_choices())
}

/// This PC's address on its local network: the first private IPv4 address of an interface that is up.
pub fn lan_address() -> Option<IpAddr> {
    let mut found: Vec<IpAddr> = if_addrs::get_if_addrs().ok()?.into_iter()
        .filter(|i| i.oper_status != if_addrs::IfOperStatus::Down)
        .map(|i| i.ip()).filter(|ip| matches!(ip, IpAddr::V4(v4) if v4.is_private())).collect();
    found.sort_by_key(|ip| !matches!(ip, IpAddr::V4(v4) if v4.octets()[0] == 192));
    found.into_iter().next()
}

/// The server friends see, for `identity` at `host`:`port`.
pub fn hosted_server(name: &str, host: &str, port: u16, identity: &str) -> anyhow::Result<Server> {
    let address = if host.parse::<std::net::Ipv6Addr>().is_ok() { format!("[{host}]:{port}") } else { format!("{host}:{port}") };
    let (address, server_name) = crate::server_address(&address)?;
    Ok(Server { name: name.into(), address, server_name, identities: vec![identity.into()], official: false, description: String::new(), saved_user: None, last_used: 0 })
}

/// The server's name: the host's, else the default.
pub fn name_of(settings: &Settings) -> &str { if settings.host_name.trim().is_empty() { DEFAULT_NAME } else { settings.host_name.trim() } }

impl Backend {
    /// Whether your own server is open to friends now: it listens on the network and takes their invite links. It stays
    /// open while this launcher runs and nothing stops the server (a stop closes it, `stop_server`).
    pub fn open_to_friends(&self) -> bool { *self.open.lock().unwrap() }

    /// Your own server's TLS address now, as it says (`Status`'s `listen`).
    fn listening(&self, settings: &Settings) -> Option<std::net::SocketAddr> {
        let live = self.live(settings)?;
        api::call(&live, &Op::Status).ok()?["listen"].as_str()?.parse().ok()
    }

    /// Opens your own server to friends (Open to LAN): restarts it to listen on the chosen address, unless it already
    /// does, and returns what to share. Your game must be closed for the restart.
    pub fn open_server(&self, settings: &Settings) -> anyhow::Result<Hosted> {
        let (share, local_network) = share_host(settings).context("This PC has no network address to share: connect it to a network, or type the address friends use.")?;
        let want = listen_address(settings)?;
        let already = self.open_to_friends() && self.listening(settings).is_some_and(|l| l.ip() == want && l.port() == settings.listen_port);
        if !already && self.live(settings).is_some() {
            ensure!(!self.game_running() && !self.game_open_elsewhere(settings), "Close the game first: opening your server to friends restarts it.");
            self.stop_server(settings)?;
        }
        *self.open.lock().unwrap() = true;
        if self.live(settings).is_none() && let Err(error) = self.start_server(settings) {
            *self.open.lock().unwrap() = false;
            return Err(error);
        }
        let live = self.live(settings).context("Your server isn't running.")?;
        let _ = api::call(&live, &Op::Set { name: "server-name".into(), value: name_of(settings).into() });
        let identity = yo3_tunnel::identity_from_pem(&std::fs::read(self.data_dir(settings).join("server.crt")).context("Your server's identity is missing")?)?;
        let server = hosted_server(name_of(settings), &share, settings.listen_port, &identity)?;
        if !already { self.diagnostics.line(&format!("Your server is open to friends on port {}", settings.listen_port)) }
        Ok(Hosted { link: multiplayer::link_for(&server), server, local_network })
    }

    /// Closes your server to friends: it stops (friends' duels end as draws) and starts again on this PC only at the
    /// next PLAY. Your game must be closed.
    pub fn close_server(&self, settings: &Settings) -> anyhow::Result<()> {
        if !self.open_to_friends() { return Ok(()) }
        ensure!(!self.game_running() && !self.game_open_elsewhere(settings), "Close the game first: closing your server to friends stops it.");
        self.stop_server_if_running(settings)?;
        *self.open.lock().unwrap() = false;
        Ok(())
    }

    /// Forgets that your server was open (it stopped by itself).
    pub fn forget_open(&self) { *self.open.lock().unwrap() = false }

    /// Where your own server listens while open to friends, and the names its certificate carries for them: the
    /// address they dial and the one it listens on.
    pub(crate) fn open_bind(&self, settings: &Settings) -> anyhow::Result<Option<(IpAddr, Vec<String>)>> {
        if !self.open_to_friends() { return Ok(None) }
        let bind = listen_address(settings)?;
        let mut names: Vec<String> = share_host(settings).map(|(host, _)| host).into_iter().collect();
        if !bind.is_unspecified() { names.push(bind.to_string()) }
        Ok(Some((bind, names)))
    }

    /// The address your own game dials while your server listens on one address only (not loopback): that address.
    pub(crate) fn own_address(&self, settings: &Settings) -> Option<(String, String)> {
        let (bind, _) = self.open_bind(settings).ok().flatten()?;
        if bind.is_unspecified() { return None }
        let host = if bind.is_ipv6() { format!("[{bind}]") } else { bind.to_string() };
        Some((format!("{host}:{}", settings.listen_port), bind.to_string()))
    }

    /// Who is on your server now, while it is open to friends.
    pub fn hosting_activity(&self, settings: &Settings) -> anyhow::Result<Activity> {
        ensure!(self.open_to_friends(), "Your server isn't open to friends.");
        let live = self.live(settings).context("Your server isn't running.")?;
        let status = api::call(&live, &Op::Status).map_err(anyhow::Error::msg)?;
        let players: Vec<String> = status["players"].as_array().into_iter().flatten()
            .filter_map(|p| p["name"].as_str().or_else(|| p.as_str()).map(str::to_owned)).collect();
        Ok(Activity { online: status["online"].as_u64().map_or(players.len(), |n| n as usize), players })
    }

    /// A new invite code for one friend's account, good for a week.
    pub fn hosting_invite(&self, settings: &Settings) -> anyhow::Result<String> {
        ensure!(self.open_to_friends(), "Open your server to friends first.");
        let live = self.live(settings).context("Your server isn't running.")?;
        let reply: Value = api::call(&live, &Op::Invite { uses: Some(1), days: Some(7) }).map_err(anyhow::Error::msg)?;
        reply["code"].as_str().map(str::to_owned).context("The server made no invite code")
    }

    /// Kicks a friend off your server (`ban`: and refuses their account from now on): the sentence to show.
    pub fn moderate(&self, settings: &Settings, player: &str, ban: bool) -> anyhow::Result<String> {
        let live = self.live(settings).context("Your server isn't running.")?;
        let who = player.to_owned();
        if ban {
            // Friends join with password accounts (invite links); a key account is this PC's own (Play as…).
            api::call(&live, &Op::Ban { who: who.clone(), reason: "Banned by the host".into(), days: None }).map_err(|error| match error.contains("key account") {
                true => anyhow::anyhow!("{player} plays with an account of this PC, not a friend's: Kick them instead."),
                false => anyhow::Error::msg(error),
            })?;
            let _ = api::call(&live, &Op::Kick { who });
            Ok(format!("{player} is banned from your server."))
        } else {
            api::call(&live, &Op::Kick { who }).map_err(anyhow::Error::msg)?;
            Ok(format!("{player} was kicked: they can sign in again."))
        }
    }
}

/// Whether the hosted server answers at the address friends use, with its own identity. From this PC that also needs
/// the router to loop back to it, so a failure says "maybe", not "no".
pub async fn reachable(hosted: &Hosted) -> bool {
    match yo3_tunnel::discover(&hosted.server.address, &hosted.server.server_name).await {
        Ok(seen) => hosted.server.identities.contains(&seen.identity),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hosted_server_is_shared_by_a_link_that_names_it_and_its_identity() {
        let identity = "ab".repeat(32);
        let server = hosted_server("Friday duels", "203.0.113.7", 7444, &identity).unwrap();
        let link = multiplayer::link_for(&server);
        let back = multiplayer::invite_link(&link).unwrap();
        assert_eq!((back.name.as_str(), back.address.as_str(), back.key()), ("Friday duels", "203.0.113.7:7444", identity.as_str()));
        assert_eq!(hosted_server("x", "::1", 7443, &identity).unwrap().address, "[::1]:7443");
    }

    #[test]
    fn the_address_to_share_is_the_hosts_own_else_this_pcs_network_address() {
        let typed = Settings { host_share: " play.example.com ".into(), ..Settings::default() };
        assert_eq!(share_host(&typed), Some(("play.example.com".into(), false)));
        if let Some((lan, local)) = share_host(&Settings::default()) {
            assert!(local && lan.parse::<IpAddr>().is_ok_and(|ip| matches!(ip, IpAddr::V4(v4) if v4.is_private())));
        }
        assert_eq!(name_of(&Settings::default()), DEFAULT_NAME);
        // A chosen address is shared when none is typed; every interface leaves it to the network address.
        let chosen = Settings { host_bind: "203.0.113.9".into(), ..Settings::default() };
        if listen_choices().iter().all(|b| b.address.to_string() != "203.0.113.9") { assert!(listen_address(&chosen).is_err(), "not this PC's") }
        if let Some(own) = listen_choices().into_iter().find(|b| b.interface_id.is_some() && b.address.is_ipv4()) {
            let on = Settings { host_bind: own.address.to_string(), host_bind_interface: own.interface_id.clone(), ..Settings::default() };
            assert_eq!(share_host(&on), Some((own.address.to_string(), true)));
        }
        assert_eq!(listen_address(&Settings::default()).unwrap().to_string(), "0.0.0.0");
    }

    #[test]
    fn the_listen_choices_start_with_every_interface_and_leave_out_loopback() {
        let choices = listen_choices();
        assert_eq!(choices[0].address.to_string(), "0.0.0.0");
        assert!(choices.iter().all(|b| !b.address.is_loopback()), "{choices:?}");
        assert!(choices.iter().all(|b| !b.label.starts_with("br-") && !b.label.starts_with("docker")), "{choices:?}");
        let ranks: Vec<u8> = ["0.0.0.0", "192.168.1.2", "10.0.0.4", "100.80.1.2", "172.18.0.1", "203.0.113.7", "::", "2001:db8::1"]
            .iter().map(|ip| listen_rank(ip.parse().unwrap())).collect();
        assert!(ranks.is_sorted(), "{ranks:?}");
    }

    #[test]
    fn an_open_server_is_your_own_listening_for_friends_named_for_them_and_without_packet_traces() {
        let root = std::env::temp_dir().join(format!("yo3-hosting-{}-{}", std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let backend = Backend::new(root.clone()).unwrap();
        let settings = Settings { host_share: "play.example.com".into(), listen_port: 7450, ..Settings::default() };
        let args = |cmd: std::process::Command| cmd.get_args().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<String>>();
        let loopback: IpAddr = std::net::Ipv4Addr::LOCALHOST.into();
        assert!(backend.open_bind(&settings).unwrap().is_none() && backend.own_address(&settings).is_none(), "closed: this PC only");
        assert!(!args(backend.server_command(&settings, loopback).unwrap()).contains(&"--no-packet-trace".to_string()));
        *backend.open.lock().unwrap() = true;
        let (bind, names) = backend.open_bind(&settings).unwrap().unwrap();
        assert_eq!((bind.to_string().as_str(), names), ("0.0.0.0", vec!["play.example.com".to_string()]), "every interface, the shared name in its certificate");
        assert!(backend.own_address(&settings).is_none(), "every interface includes loopback: your game dials it as before");
        let open = args(backend.server_command(&settings, bind).unwrap());
        // Friends' chat lines and names stay out of the session logs (they go into Report a problem's export).
        assert!(open.contains(&"--no-packet-trace".to_string()), "{open:?}");
        assert!(open.windows(2).any(|w| w[0] == "--data-dir" && w[1] == backend.data_dir(&settings).to_string_lossy()), "your own server's data: {open:?}");
        assert!(open.windows(2).any(|w| w == ["--auth-port", "7450"]), "{open:?}");
        // Listening on one of this PC's addresses only: your own game dials that address, named in the certificate.
        if let Some(own) = listen_choices().into_iter().find(|b| b.interface_id.is_some() && b.address.is_ipv4()) {
            let one = Settings { host_bind: own.address.to_string(), host_bind_interface: own.interface_id.clone(), ..settings.clone() };
            assert_eq!(backend.own_address(&one), Some((format!("{}:7450", own.address), own.address.to_string())));
            assert!(backend.open_bind(&one).unwrap().unwrap().1.contains(&own.address.to_string()));
        }
        backend.forget_open();
        assert!(!backend.open_to_friends() && backend.open_bind(&settings).unwrap().is_none());
        drop(backend);
        std::fs::remove_dir_all(root).unwrap();
    }
}
