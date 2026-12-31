//! Open to LAN (#37, #111): your own Singleplayer server, its data and your account,
//! also listening on every interface (or the one you chose) for friends, who make password accounts with invite codes.
//! Your own player stays the owner and admin (a player on this PC is one). It stays open while the launcher runs.
//! Friends get an invite link that carries the address and the server's identity (`multiplayer::invite_link`).
use std::net::IpAddr;
use anyhow::{Context, ensure};
use serde_json::Value;
use yo3_server::api::{self, Op};
use crate::{Backend, Settings, multiplayer::{self, Server}, network::BindAddress, options::Change};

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
    if let Ok(ip) = listen_address(settings, &listen_choices()) && !ip.is_unspecified() { return Some((ip.to_string(), true)) }
    lan_address().map(|ip| (ip.to_string(), true))
}

/// What the host can listen on: every interface (the first, the default) or one of this PC's addresses, the likely
/// ones first (a home network's, then a VPN's). Loopback addresses and the bridges of containers and virtual machines
/// are left out: friends can't reach them.
pub fn listen_choices() -> Vec<BindAddress> {
    const BRIDGES: [&str; 9] = ["br-", "docker", "veth", "virbr", "cni", "podman", "lxcbr", "flannel", "vEthernet (WSL"];
    let all = crate::network::bindings().unwrap_or_else(|_| crate::network::defaults());
    let mut choices: Vec<_> = all.into_iter().filter(|b| !b.address.is_loopback() && b.label != "lo")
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
fn listen_address(settings: &Settings, choices: &[BindAddress]) -> anyhow::Result<IpAddr> {
    let chosen = if settings.host_bind.trim().is_empty() { "0.0.0.0" } else { settings.host_bind.trim() };
    if chosen.parse::<IpAddr>().is_ok_and(|ip| ip.is_unspecified()) { return Ok(chosen.parse()?) }
    crate::network::resolve(chosen, settings.host_bind_interface.as_deref(), choices)
}

/// The VPN an interface belongs to, by its name (Linux's or Windows') or the shared range VPNs such as Tailscale and
/// NetBird hand out; `None` for a home network's. One whose name says nothing to a player is just "VPN".
fn vpn(b: &BindAddress) -> Option<String> {
    let name = b.label.to_ascii_lowercase();
    for (part, known) in [("tailscale", "Tailscale"), ("netbird", "NetBird"), ("zerotier", "ZeroTier"), ("hamachi", "Hamachi"), ("radmin", "Radmin VPN"), ("wireguard", "WireGuard"), ("openvpn", "OpenVPN")] {
        if name.contains(part) { return Some(known.into()) }
    }
    let numbered = |prefix: &str| name.strip_prefix(prefix).is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()));
    if numbered("wt") { return Some("NetBird".into()) }
    if numbered("wg") { return Some("WireGuard".into()) }
    let shared = matches!(b.address, IpAddr::V4(v4) if v4.octets()[0] == 100 && (64..128).contains(&v4.octets()[1]));
    (shared || numbered("tun") || numbered("tap") || name.starts_with("zt") || name.starts_with("nm-xfrm") || name.contains("vpn")).then(|| "VPN".into())
}

fn private(ip: IpAddr) -> bool { matches!(ip, IpAddr::V4(v4) if v4.is_private()) }

/// This PC's address on its home network, among `choices` (`listen_choices`, the likely ones first).
fn home_address(choices: &[BindAddress]) -> Option<IpAddr> {
    choices.iter().find(|b| b.interface_id.is_some() && private(b.address) && vpn(b).is_none()).map(|b| b.address)
}

/// This PC's address on its local network: its home network's, else another private one.
pub fn lan_address() -> Option<IpAddr> {
    let choices = listen_choices();
    home_address(&choices).or_else(|| choices.iter().find(|b| private(b.address)).map(|b| b.address))
}

/// The network friends come from: the one choice behind the address your server listens on and the one its invites carry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Network {
    /// Every connection of this PC, the default; invites carry its address on the home network (`None`: it is on none now).
    All(BindAddress, Option<IpAddr>),
    /// One connection only (`listen_choices`), such as a VPN's, with a name a player knows.
    One(String, BindAddress),
    /// The internet: every connection, and friends dial the address the host types.
    Internet,
}
impl Network {
    fn of(b: &BindAddress, home: Option<IpAddr>) -> Self {
        if b.interface_id.is_none() { return Network::All(b.clone(), home.filter(|_| b.address.is_ipv4())) }
        let kind = vpn(b).or_else(|| private(b.address).then(|| "Home network".into()));
        Network::One(kind.unwrap_or_else(|| b.label.clone()), b.clone())
    }
    /// Its name on the panel.
    pub fn name(&self) -> String {
        match self { Network::All(b, _) if b.address.is_ipv6() => "All networks (IPv6)".into(), Network::All(..) => "All networks".into(), Network::One(name, _) => name.clone(), Network::Internet => "Internet".into() }
    }
}
impl std::fmt::Display for Network {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name())?;
        match self { Network::All(_, Some(ip)) => write!(f, " — {ip}"), Network::One(name, b) if *name != b.label => write!(f, " ({}) — {}", b.label, b.address), Network::One(_, b) => write!(f, " — {}", b.address), Network::Internet => f.write_str(" — an address you type"), Network::All(..) => Ok(()) }
    }
}

/// The networks offered on this PC, and the one the settings say (`None`: a connection that is off now).
pub fn networks(settings: &Settings) -> (Vec<Network>, Option<Network>) { networks_among(settings, &listen_choices()) }

fn networks_among(settings: &Settings, choices: &[BindAddress]) -> (Vec<Network>, Option<Network>) {
    let home = home_address(choices);
    let chosen = if !settings.host_share.trim().is_empty() { Some(Network::Internet) } else {
        let ip = listen_address(settings, choices).ok();
        let id = settings.host_bind_interface.as_deref();
        choices.iter().find(|b| Some(b.address) == ip && (id.is_none() || b.interface_id.as_deref() == id)).map(|b| Network::of(b, home))
    };
    // Every IPv6 connection only matters to one who chose it: an IPv6 internet address listens there by itself.
    let mut all: Vec<Network> = choices.iter().map(|b| Network::of(b, home)).filter(|n| !matches!(n, Network::All(b, _) if b.address.is_ipv6()) || chosen.as_ref() == Some(n)).collect();
    all.push(Network::Internet);
    (all, chosen)
}

/// What choosing `network` saves; `share` is the address typed for the internet.
pub fn network_changes(settings: &Settings, network: &Network, share: &str) -> [Change; 2] {
    let on = |b: &BindAddress| Change::HostBind(b.address.to_string(), b.interface_id.clone());
    let bind = match network {
        Network::All(b, _) | Network::One(_, b) => on(b),
        // The internet already, through one connection: it stays on that one.
        Network::Internet if !settings.host_share.trim().is_empty() && !settings.host_bind.trim().is_empty() => Change::HostBind(settings.host_bind.clone(), settings.host_bind_interface.clone()),
        Network::Internet => Change::HostBind(if share.trim().parse::<std::net::Ipv6Addr>().is_ok() { "::" } else { "0.0.0.0" }.into(), None),
    };
    [bind, Change::HostShare(if *network == Network::Internet { share.trim().into() } else { String::new() })]
}

/// The server friends see, for `identity` at `host`:`port`.
pub fn hosted_server(name: &str, host: &str, port: u16, identity: &str) -> anyhow::Result<Server> {
    let address = if host.parse::<std::net::Ipv6Addr>().is_ok() { format!("[{host}]:{port}") } else { format!("{host}:{port}") };
    let (address, server_name) = crate::server_address(&address)?;
    Ok(Server { name: name.into(), address, server_name, identities: vec![identity.into()], official: false, description: String::new(), saved_user: None, last_used: 0 })
}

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
        let want = listen_address(settings, &listen_choices()).context("The network your friends are on isn't connected on this PC now. Connect it, or choose Change to say where they are.")?;
        let (share, local_network) = share_host(settings).context("This PC has no network address to share: connect it to a network, or choose Change and type the address friends use.")?;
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
        // The server's own name; one nobody named yet takes the default friends see.
        let name = self.server_name(settings)?;
        if name == DEFAULT_NAME { let _ = api::call(&live, &Op::Set { name: crate::anime_cards::SERVER_NAME.into(), value: name.clone() }); }
        let identity = yo3_tunnel::identity_from_pem(&std::fs::read(self.data_dir(settings).join("server.crt")).context("Your server's identity is missing")?)?;
        let server = hosted_server(&name, &share, settings.listen_port, &identity)?;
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
        let bind = listen_address(settings, &listen_choices())?;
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

    /// The friends on your server now, while it is open to them.
    pub fn hosting_activity(&self, settings: &Settings) -> anyhow::Result<Activity> {
        ensure!(self.open_to_friends(), "Your server isn't open to friends.");
        let live = self.live(settings).context("Your server isn't running.")?;
        let status = api::call(&live, &Op::Status).map_err(anyhow::Error::msg)?;
        let own = self.own_players(settings)?;
        let players: Vec<String> = status["players"].as_array().into_iter().flatten()
            .filter_map(|p| p["name"].as_str().or_else(|| p.as_str()).map(str::to_owned)).filter(|p| !own.contains(p)).collect();
        Ok(Activity { online: status["online"].as_u64().map_or(players.len(), |n| n as usize), players })
    }

    /// A new invite code for one friend's account, good for a week.
    pub fn hosting_invite(&self, settings: &Settings) -> anyhow::Result<String> {
        ensure!(self.open_to_friends(), "Open your server to friends first.");
        let live = self.live(settings).context("Your server isn't running.")?;
        let reply: Value = api::call(&live, &Op::Invite { uses: Some(1), days: Some(7) }).map_err(anyhow::Error::msg)?;
        reply["code"].as_str().map(str::to_owned).context("The server made no invite code")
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
        // A chosen address is shared when none is typed; every interface leaves it to the network address.
        let chosen = Settings { host_bind: "203.0.113.9".into(), ..Settings::default() };
        if listen_choices().iter().all(|b| b.address.to_string() != "203.0.113.9") { assert!(listen_address(&chosen, &listen_choices()).is_err(), "not this PC's") }
        if let Some(own) = listen_choices().into_iter().find(|b| b.interface_id.is_some() && b.address.is_ipv4()) {
            let on = Settings { host_bind: own.address.to_string(), host_bind_interface: own.interface_id.clone(), ..Settings::default() };
            assert_eq!(share_host(&on), Some((own.address.to_string(), true)));
        }
        assert_eq!(listen_address(&Settings::default(), &listen_choices()).unwrap().to_string(), "0.0.0.0");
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
    fn one_choice_says_where_the_server_listens_and_what_invites_carry() {
        let b = |id: &str, label: &str, ip: &str| BindAddress { interface_id: (!id.is_empty()).then(|| id.into()), label: label.into(), address: ip.parse().unwrap() };
        let pc = [b("", "All IPv4 interfaces", "0.0.0.0"), b("2", "eno1", "192.168.1.2"), b("3", "Ethernet 2", "10.0.0.4"), b("4", "tailscale0", "100.80.1.2"), b("5", "wt0", "100.90.1.2")];
        let apply = |from: &Settings, network: &Network, share: &str| {
            let mut s = from.clone();
            for c in network_changes(from, network, share) { c.apply(&mut s).unwrap() }
            s
        };
        let fresh = Settings::default();
        let (all, chosen) = networks_among(&fresh, &pc);
        assert_eq!(all.iter().map(ToString::to_string).collect::<Vec<_>>(), ["All networks — 192.168.1.2", "Home network (eno1) — 192.168.1.2", "Home network (Ethernet 2) — 10.0.0.4",
            "Tailscale (tailscale0) — 100.80.1.2", "NetBird (wt0) — 100.90.1.2", "Internet — an address you type"]);
        assert_eq!(chosen.as_ref(), Some(&all[0]), "every network by default");
        // Each choice comes back as itself, and none leaves another's address behind.
        for network in &all {
            let saved = apply(&fresh, network, "play.example.com");
            assert_eq!(networks_among(&saved, &pc).1.as_ref(), Some(network));
            assert_eq!(saved.host_share.is_empty(), *network != Network::Internet);
            let back = apply(&saved, &all[0], "play.example.com");
            assert_eq!((back.host_bind.as_str(), back.host_bind_interface, back.host_share.as_str()), ("0.0.0.0", None, ""), "{network} then every network");
        }
        // A VPN that is off now isn't any of them: nothing is chosen for the host, and nothing opens wider.
        assert_eq!(networks_among(&apply(&fresh, &all[3], ""), &pc[..3]).1, None);
        // One connection stays that one when its address changes (DHCP), also with an address typed.
        let one = Settings { host_bind: "10.0.0.9".into(), host_bind_interface: Some("3".into()), ..Settings::default() };
        assert_eq!(networks_among(&one, &pc).1.as_ref(), Some(&all[2]));
        let kept = apply(&Settings { host_share: "play.example.com".into(), ..one }, &Network::Internet, "play.example.org");
        assert_eq!((kept.host_bind.as_str(), kept.host_share.as_str()), ("10.0.0.9", "play.example.org"));
        // Every IPv6 connection is listed only for one who chose it.
        let v6 = [&pc[..], &[b("", "All IPv6 interfaces", "::")]].concat();
        assert_eq!(networks_among(&fresh, &v6).0, all);
        let (listed, chosen) = networks_among(&Settings { host_bind: "::".into(), ..Settings::default() }, &v6);
        assert!(listed.len() == all.len() + 1 && chosen.is_some_and(|n| listed.contains(&n)));
        // An IPv6 address needs a server that listens on IPv6.
        assert_eq!(apply(&fresh, &Network::Internet, "2001:db8::1").host_bind, "::");
        assert_eq!(vpn_names(&["zt7nn", "nm-xfrm-13", "Radmin VPN", "wlan0", "Wi-Fi", "eth0", "wtf"]), ["VPN", "VPN", "Radmin VPN"]);
    }
    fn vpn_names(labels: &[&str]) -> Vec<String> {
        labels.iter().filter_map(|l| vpn(&BindAddress { interface_id: Some("1".into()), label: (*l).into(), address: "192.168.7.7".parse().unwrap() })).collect()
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
