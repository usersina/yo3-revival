use std::net::IpAddr;
use std::path::PathBuf;

use clap::{CommandFactory, FromArgMatches};
use clap::parser::ValueSource;
use yo3_server::cli::{Args, Admin};
use yo3_server::accounts::Directory;
use std::io::{Read, Write, IsTerminal};
use std::sync::{Arc, Mutex};

use serde_json::Value;
use yo3_server::admin as live;
use yo3_server::api::{self, Op};
use yo3_server::{Config, start};

/// The private launcher profile (`HOST` is a placeholder when no address was supplied).
fn profile(a: &Args, key: &str) -> String {
    let host = a.advertise.as_deref().unwrap_or("HOST");
    let address = match host.parse::<IpAddr>() { Ok(IpAddr::V6(_)) => format!("[{host}]"), _ => host.to_string() };
    serde_json::json!({ "server": format!("{address}:{}", a.auth_port), "server_name": host,
        "certificate": "server.crt", "key": key }).to_string()
}

fn print_key(a: &Args, key: &str) {
    println!("Private launcher profile (save as client.json; keep it to this friend):\n{}", profile(a, key));
    if a.advertise.is_none() {
        println!("\nReplace HOST with the address friends reach the server at (or pass --advertise ADDRESS).");
    }
}

/// The settings of a stopped server's data folder, with the game's banlist names when `banlists` (a banlist by name
/// needs them; by id it doesn't).
fn offline_settings(data_dir: &std::path::Path, game_dir: &std::path::Path, banlists: bool) -> anyhow::Result<yo3_server::settings::Live> {
    let banlists = if !banlists { vec![] } else { yo3_data::GameData::load(game_dir).map(|data| {
        data.regulations.iter().map(|r| (r.id, data.text(r.name_id).unwrap_or_default().to_string())).collect()
    }).unwrap_or_default() };
    // An existing database gets its upgrade steps first (a server from before the card groups keeps its printed cards).
    if data_dir.join("server.db").is_file() { yo3_server::store::initialize(data_dir)?; }
    Ok(yo3_server::settings::Live::open(Some(&data_dir.join("settings.json")), banlists)?)
}

/// Fills what the command line left at its default from the TOML file (a flag wins over the file); the file's engine
/// path, for the server to find (`YO3_ENGINE`).
fn apply_file(a: &mut Args, matches: &clap::ArgMatches) -> anyhow::Result<Option<std::path::PathBuf>> {
    let Some((_, file)) = yo3_server::config::FileConfig::find(a.config.as_deref())? else { return Ok(None) };
    let unset = |id: &str| matches.value_source(id) != Some(ValueSource::CommandLine)
        && matches.subcommand().and_then(|(_, sub)| sub.value_source(id)) != Some(ValueSource::CommandLine);
    if let Some(v) = file.bind && unset("bind") { a.bind = v }
    if let Some(v) = file.auth_port && unset("auth_port") { a.auth_port = v }
    if let Some(v) = file.http_port && unset("http_port") { a.http_port = v }
    if let Some(v) = file.dashboard_port && unset("dashboard_port") { a.dashboard_port = Some(v) }
    if let Some(v) = file.dashboard_socket && unset("dashboard_socket") { a.dashboard_socket = Some(v) }
    if let Some(v) = file.dashboard_origin && unset("dashboard_origin") { a.dashboard_origin = Some(v) }
    if let Some(v) = file.staff_mfa && unset("staff_mfa") { a.staff_mfa = v }
    if let Some(v) = file.dashboard_files && unset("dashboard_files") { a.dashboard_files = Some(v) }
    if let Some(v) = file.dashboard_public_backups && unset("dashboard_public_backups") { a.dashboard_public_backups = v }
    if let Some(v) = file.advertise && unset("advertise") { a.advertise = Some(v) }
    if let Some(v) = file.game_dir && unset("game_dir") { a.game_dir = Some(v) }
    if let Some(v) = file.data_dir && unset("data_dir") { a.data_dir = v }
    if let Some(v) = file.log_dir && unset("log_dir") { a.log_dir = v }
    if let Some(v) = file.auth_cert && unset("auth_cert") { a.auth_cert = Some(v) }
    if let Some(v) = file.auth_key && unset("auth_key") { a.auth_key = Some(v) }
    // A hosted server's privacy (#37): no raw packet files and no packet traces in the session log.
    if file.packet_log == Some(false) {
        if unset("no_packet_log") { a.no_packet_log = true }
        if unset("no_packet_trace") { a.no_packet_trace = true }
    }
    Ok(file.engine)
}

/// The API operation a subcommand is (None for the ones that work on the files themselves).
fn operation(command: &Admin) -> anyhow::Result<Option<Op>> {
    Ok(Some(match command {
        Admin::InitAuth { .. } | Admin::Restore { .. } | Admin::Backups | Admin::CardProfile { .. } | Admin::BootstrapAdmin { .. } => return Ok(None),
        Admin::Profile { who, .. } | Admin::Key { who, .. } => Op::Key { who: who.clone() },
        Admin::Accounts => Op::Accounts,
        Admin::AddAccount { name, also, .. } => Op::CreateAccount { names: name.iter().cloned().chain(also.iter().cloned()).collect() },
        Admin::AddPlayer { who, name, .. } => Op::AddPlayer { who: who.clone(), name: name.clone() },
        Admin::Rename { old, new, .. } => Op::Rename { old: old.clone(), new: new.clone() },
        Admin::SetCountry { who, code, .. } => Op::SetCountry { who: who.clone(), code: code.clone() },
        Admin::Countries => Op::Countries,
        Admin::GrantTitle { player, title, .. } => Op::GrantTitle { player: player.clone(), title: title.clone() },
        Admin::Titles => Op::Titles,
        Admin::GiveBp { who, amount, .. } => Op::GiveBp { who: who.clone(), amount: *amount },
        Admin::GiveCards { player, card, art, count, .. } => Op::GiveCards { player: player.clone(), card: card.clone(), art: *art, count: *count },
        Admin::UnlockCards { player, .. } => Op::UnlockCards { player: player.clone() },
        Admin::GiveRecipe { player, deck, cards, .. } => Op::GiveRecipe { player: player.clone(), deck: deck.clone(), cards: *cards },
        Admin::Recipes => Op::Recipes,
        Admin::CardTags { player } => Op::CardTags { player: player.clone() },
        Admin::TagCard { card, tag, player, off, .. } => Op::TagCard { player: player.clone(), card: card.clone(), tag: tag.clone(), off: *off },
        Admin::Decks { player } => Op::Decks { player: player.clone() },
        Admin::PlayerBanlists { player } => Op::PlayerBanlist { player: player.clone(), request: serde_json::json!({ "op": "banlists" }) },
        Admin::ImportBanlist { file, player, name } => {
            let conf = std::fs::read(file).map_err(|e| anyhow::anyhow!("{file}: {e}"))?;
            Op::PlayerBanlist { player: player.clone(), request: serde_json::json!({ "op": "banlist_import", "conf": String::from_utf8_lossy(&conf), "name": name.clone().unwrap_or_default() }) }
        }
        Admin::ExportBanlist { name, player, .. } => Op::PlayerBanlist { player: player.clone(), request: serde_json::json!({ "op": "banlist_export", "name": name }) },
        Admin::RemoveBanlist { name, player } => Op::PlayerBanlist { player: player.clone(), request: serde_json::json!({ "op": "banlist_delete", "name": name }) },
        Admin::ImportDeck { deck, player, name, .. } => {
            let (text, file_name) = if deck.trim_start().starts_with("ydke://") { (deck.clone(), None) } else {
                let path = std::path::Path::new(deck);
                (std::fs::read_to_string(path).map_err(|e| anyhow::anyhow!("{deck}: {e}"))?, path.file_stem().map(|n| n.to_string_lossy().into_owned()))
            };
            Op::ImportDeck { player: player.clone(), name: name.clone().or(file_name).unwrap_or_default(), ydk: text }
        }
        Admin::ExportDeck { deck, player, .. } => Op::ExportDeck { player: player.clone(), deck: deck.clone() },
        Admin::RenameDeck { deck, name, player, .. } => Op::RenameDeck { player: player.clone(), deck: deck.clone(), name: name.clone() },
        Admin::DeleteDeck { deck, player, .. } => Op::DeleteDeck { player: player.clone(), deck: deck.clone() },
        Admin::AddCode { code, bp, uses, .. } => Op::AddCode { code: code.clone(), bp: *bp, uses: *uses },
        Admin::RemoveCode { code, .. } => Op::RemoveCode { code: code.clone() },
        Admin::Codes => Op::Codes,
        Admin::Invite { uses, days, .. } => Op::Invite { uses: (*uses > 0).then_some(*uses), days: *days },
        Admin::Invites => Op::Invites,
        Admin::Backup { .. } => Op::BackUp,
        Admin::ResetCode { user, .. } => Op::ResetCode { user: user.clone(), code: String::new().into() },
        Admin::SetRole { user, role, .. } => Op::SetRole { user: user.clone(), role: role.clone() },
        Admin::StaffMfaReset { user } => Op::StaffMfaReset { user: user.clone() },
        Admin::Provider => Op::Provider,
        // The token comes from stdin in `admin`, never from the arguments; none keeps the saved one, empty removes it.
        Admin::SetProvider { url, model, clear_token, .. } => Op::SetProvider { url: url.clone(), model: model.clone(), token: clear_token.then(|| yo3_server::model::Secret(String::new())) },
        Admin::ClearProvider { .. } => Op::ClearProvider,
        Admin::SaveProvider { id, name, service, url, model, clear_token, .. } => Op::SaveProvider { id: id.clone(), name: name.clone(),
            service: serde_json::from_value(serde_json::json!(service)).map_err(|_| anyhow::anyhow!("--service is openai, anthropic, gemini, openrouter or compatible"))?,
            url: url.clone(), model: model.clone(), token: clear_token.then(|| yo3_server::model::Secret(String::new())) },
        Admin::UseProvider { id, .. } => Op::UseProvider { id: Some(id.clone()).filter(|i| !i.eq_ignore_ascii_case("none")) },
        Admin::DuplicateProvider { id, .. } => Op::DuplicateProvider { id: id.clone() },
        Admin::RemoveProvider { id, .. } => Op::RemoveProvider { id: id.clone() },
        Admin::ProviderModels { url, id, .. } => Op::ProviderModels { url: url.clone(), token: None, id: id.clone(), service: None },
        Admin::TestProvider { url, model, id, .. } => Op::TestProvider { url: url.clone(), model: model.clone(), token: None, id: id.clone(), service: None },
        // The caller creates the setup code before the operation, for a stable, secret-free receipt.
        Admin::AddUser { user, .. } => Op::AddUser { user: user.clone(), code: String::new().into() },
        Admin::Settings | Admin::Share { .. } => Op::Settings,
        Admin::Set { name, value, .. } => Op::Set { name: name.clone(), value: value.clone() },
        Admin::Reset { name, .. } => Op::Reset { name: name.clone() },
        Admin::Audit { limit } => Op::Audit { limit: Some(*limit) },
        Admin::ProblemReports { who, limit } => Op::ProblemReports { who: who.clone(), limit: Some(*limit) },
        Admin::ProblemReport { id, .. } => Op::ProblemReport { id: id.clone() },
        Admin::Stop { .. } => return Ok(None),
        Admin::Kick { who, .. } => Op::Kick { who: who.clone() },
        Admin::Dev { who, command } => Op::Dev { who: who.clone(), line: command.join(" ") },
        Admin::Ban { who, reason, days, .. } => Op::Ban { who: who.clone(), reason: reason.clone(), days: *days },
        Admin::Restrict { who, reason, days, .. } => Op::Restrict { who: who.clone(), reason: reason.clone(), days: *days },
        Admin::Lift { who, .. } => Op::Lift { who: who.clone() },
        Admin::Mute { who, reason, minutes, .. } => Op::Mute { who: who.clone(), reason: reason.clone(), minutes: *minutes },
        Admin::Unmute { who, .. } => Op::Unmute { who: who.clone() },
        Admin::SignOut { who, .. } => Op::SignOut { who: who.clone() },
        Admin::Reports { status, limit } => Op::Reports { status: status.clone(), limit: *limit },
        Admin::HandleReport { id, dismiss, note } => Op::HandleReport { id: *id, status: if *dismiss { "dismissed" } else { "handled" }.into(), note: note.clone() },
        Admin::SetBanlist { who, banlist } => Op::SetBanlist { who: who.clone(), banlist: banlist.clone() },
        Admin::Banlists => Op::Banlists,
        Admin::Events => Op::Events,
        Admin::CreateEvent { kind, name, start, end, regulation, participation_bp, threshold, threshold_bp } => Op::CreateEvent {
            kind: kind.clone(), name: name.clone(), start: start.clone(), end: end.clone(), regulation: regulation.clone(),
            participation_bp: *participation_bp, threshold: *threshold, threshold_bp: *threshold_bp },
        Admin::EditEvent { id, name, start, end, regulation, participation_bp, threshold, threshold_bp } => Op::EditEvent {
            id: *id, name: name.clone(), start: start.clone(), end: end.clone(), regulation: regulation.clone(),
            participation_bp: *participation_bp, threshold: *threshold, threshold_bp: *threshold_bp },
        Admin::CancelEvent { id } => Op::CancelEvent { id: *id },
        Admin::Championships => Op::Championships,
        Admin::CreateChampionship { name, entry_open, entry_close, start, min_duels, participation_bp, finalist_bp, winner_bp } => Op::CreateChampionship {
            name: name.clone(), entry_open: entry_open.clone(), entry_close: entry_close.clone(), start: start.clone(), min_duels: *min_duels,
            participation_bp: *participation_bp, finalist_bp: *finalist_bp, winner_bp: *winner_bp },
        Admin::EditChampionship { id, name, entry_open, entry_close, start, min_duels, participation_bp, finalist_bp, winner_bp } => Op::EditChampionship {
            id: *id, name: name.clone(), entry_open: entry_open.clone(), entry_close: entry_close.clone(), start: start.clone(), min_duels: *min_duels,
            participation_bp: *participation_bp, finalist_bp: *finalist_bp, winner_bp: *winner_bp },
        Admin::CancelChampionship { id } => Op::CancelChampionship { id: *id },
        Admin::DeleteAccount { who, yes, .. } => {
            anyhow::ensure!(*yes, "delete-account deletes {who:?} and everything kept for it for good: add --yes to go on");
            Op::DeleteAccount { who: who.clone() }
        }
        Admin::DeletePlayer { player, yes, .. } => {
            anyhow::ensure!(*yes, "delete-player deletes {player:?} and everything kept for them for good: add --yes to go on");
            Op::DeletePlayer { player: player.clone() }
        }
        Admin::Maintenance { minutes, message, off, .. } => Op::Maintenance { minutes: *minutes, message: message.clone(), off: *off },
    }))
}

/// Runs an admin command: through the running server's admin API when one answers for this data folder, else on the
/// folder itself (holding its lock, as a server does), through the same operation. Both write the audit log.
fn admin(a: &Args, command: Admin, game_dir: PathBuf) -> anyhow::Result<()> {
    match &command {
        Admin::InitAuth { names } => {
            let tls = yo3_server::auth::initialize(&a.data_dir, names.clone())?;
            println!("Public certificate: {}\nPrivate server key: {}", tls.certificate.display(), tls.private_key.display());
            return Ok(());
        }
        // Restoring comes before opening the database: the one being replaced may be the damaged one.
        Admin::Restore { which } => {
            let _lock = yo3_server::store::lock(&a.data_dir)?;
            let from = yo3_server::store::restore(&a.data_dir, which)?;
            println!("Restored the backup from {}.", from.file_name().unwrap_or_default().to_string_lossy());
            return Ok(());
        }
        Admin::CardProfile { output, profile } => {
            // With the added cards (#75), as the running server has them.
            let (data, _) = yo3_server::game_data(&game_dir)?;
            let dir = yo3_server::engine::Engine::dir().ok_or_else(|| anyhow::anyhow!("the engine folder is missing: run engine/fetch.sh (or set YO3_ENGINE_DIR)"))?;
            let loaded = yo3_server::profile::Profile::load(profile, data.cards.iter(), &dir).map_err(|e| anyhow::anyhow!(e))?;
            std::fs::write(output, loaded.render())?;
            println!("Wrote the {} profile ({} cards, hash {}) to {}.", loaded.name, loaded.targets.len(), loaded.hash(), output.display());
            return Ok(());
        }
        Admin::Backups => {
            for backup in yo3_server::store::backups(&a.data_dir) { println!("{}", backup.file_name().unwrap_or_default().to_string_lossy()) }
            return Ok(());
        }
        _ => {}
    }
    if let Admin::Stop {request_id,run_id} = &command {
        let live=live::running(&a.data_dir).ok_or_else(||anyhow::anyhow!("No server is running on {}",a.data_dir.display()))?;
        let id=request_id.clone().unwrap_or_else(yo3_server::logins::new_token);
        anyhow::ensure!(api::mutation::valid_request_id(&id),"Invalid request ID");
        let run_id=match run_id {Some(id)=>id.clone(),None=>api::call(&live,&Op::Status).map_err(anyhow::Error::msg)?["run_id"].as_str().ok_or_else(||anyhow::anyhow!("No run identity"))?.into()};
        println!("Request ID: {id}\nRun ID: {run_id}\nRetry with: stop --request-id {id} --run-id {run_id}");std::io::stdout().flush()?;
        let result=api::call_as_request(&live,&Op::Shutdown {run_id},&a.by,&id).map_err(anyhow::Error::msg)?;
        return show(a,&command,&result,None)
    }
    let mut op = operation(&command)?.expect("an API operation");
    if let Admin::AddUser { user, request_id, code_stdin } | Admin::ResetCode { user, request_id, code_stdin } = &command {
        let id = request_id.clone().unwrap_or_else(yo3_server::logins::new_token);
        anyhow::ensure!(api::mutation::valid_request_id(&id), "invalid request ID (16–128 letters, digits, hyphens or underscores)");
        let code = if *code_stdin {
            anyhow::ensure!(!std::io::stdin().is_terminal(), "pipe the original code from a private file; do not type it into an echoing terminal");
            let mut code = String::new(); std::io::stdin().take(128).read_to_string(&mut code)?; code.trim().to_string()
        } else { yo3_server::logins::new_code() };
        api::credentials::AccessCode::from(code.clone()).validate()?;
        match &mut op { Op::AddUser { code: value, .. } | Op::ResetCode { code: value, .. } => *value = code.clone().into(), _ => unreachable!() }
        eprintln!("Request ID: {id} (retry with --request-id ID --code-stdin and the original code)");
        println!("Prepared code for {user}: {code} (not confirmed yet; keep it for a retry)");
        std::io::stdout().flush()?;
        let result = call_request(a, &op, &game_dir, &id)?;
        return show(a, &command, &result, None)
    }
    if let Admin::SetProvider { token_stdin: true, .. } | Admin::SaveProvider { token_stdin: true, .. } | Admin::ProviderModels { token_stdin: true, .. } | Admin::TestProvider { token_stdin: true, .. } = &command {
        anyhow::ensure!(!std::io::stdin().is_terminal(), "pipe the API token from a private file or a password manager; do not type it into an echoing terminal");
        let mut token = String::new(); std::io::stdin().take(4096).read_to_string(&mut token)?;
        let token = token.trim().to_string();
        anyhow::ensure!(!token.is_empty(), "stdin held no token");
        match &mut op { Op::SetProvider { token: t, .. } | Op::SaveProvider { token: t, .. } | Op::ProviderModels { token: t, .. } | Op::TestProvider { token: t, .. } => *t = Some(yo3_server::model::Secret(token)), _ => unreachable!() }
    }
    if let Admin::Share { .. } = &command {
        // Before any request: what friends dial is the host's to say.
        anyhow::ensure!(a.advertise.is_some(), "pass --advertise ADDRESS: the address friends reach this server at (an IP or a name in its certificate)");
    }
    let mut result = if let Admin::Backup { request_id, .. } | Admin::GiveBp { request_id, .. } | Admin::AddCode { request_id, .. } | Admin::RemoveCode { request_id, .. } | Admin::Invite { request_id, .. }
        | Admin::DeleteAccount { request_id, .. } | Admin::DeletePlayer { request_id, .. } | Admin::Kick { request_id, .. } | Admin::Ban { request_id, .. } | Admin::Restrict { request_id, .. } | Admin::Lift { request_id, .. }
        | Admin::Mute { request_id, .. } | Admin::Unmute { request_id, .. } | Admin::SignOut { request_id, .. }
        | Admin::Set { request_id, .. } | Admin::Reset { request_id, .. } | Admin::Maintenance { request_id, .. }
        | Admin::GiveCards { request_id, .. } | Admin::UnlockCards { request_id, .. } | Admin::ImportDeck { request_id, .. } | Admin::RenameDeck { request_id, .. } | Admin::DeleteDeck { request_id, .. } | Admin::TagCard { request_id, .. } | Admin::GiveRecipe { request_id, .. } | Admin::GrantTitle { request_id, .. }
        | Admin::AddAccount { request_id, .. } | Admin::Key { request_id, .. } | Admin::Profile { request_id, .. }
        | Admin::AddPlayer { request_id, .. } | Admin::Rename { request_id, .. } | Admin::SetCountry { request_id, .. } | Admin::SetRole { request_id, .. }
        | Admin::SetProvider { request_id, .. } | Admin::ClearProvider { request_id } | Admin::SaveProvider { request_id, .. } | Admin::UseProvider { request_id, .. }
        | Admin::DuplicateProvider { request_id, .. } | Admin::RemoveProvider { request_id, .. } = &command {
        let id = request_id.clone().unwrap_or_else(yo3_server::logins::new_token);
        anyhow::ensure!(api::mutation::valid_request_id(&id), "invalid request ID (16–128 letters, digits, hyphens or underscores)");
        eprintln!("Request ID: {id} (reuse with --request-id if the answer is lost)");
        call_request(a, &op, &game_dir, &id)?
    } else { call(a, &op, &game_dir)? };
    if let Admin::Share { invite: true, request_id } = &command {
        let id = request_id.clone().unwrap_or_else(yo3_server::logins::new_token);
        anyhow::ensure!(api::mutation::valid_request_id(&id), "invalid request ID (16–128 letters, digits, hyphens or underscores)");
        eprintln!("Request ID: {id} (reuse with --request-id if the invite answer is lost)");
        result["invite"] = call_request(a, &Op::Invite { uses: Some(1), days: Some(7) }, &game_dir, &id)?;
    }
    if let Admin::ExportBanlist { out, .. } = &command {
        let conf = result["conf"].as_str().unwrap_or_default();
        match out {
            Some(path) => { std::fs::write(path, conf).map_err(|e| anyhow::anyhow!("{path}: {e}"))?; eprintln!("{}", result["message"].as_str().unwrap_or_default()); }
            None => print!("{conf}"),
        }
        return Ok(());
    }
    if let Admin::ExportDeck { out, .. } = &command {
        let ydk = result["ydk"].as_str().unwrap_or_default();
        let (message, link) = (result["message"].as_str().unwrap_or_default(), result["link"].as_str().unwrap_or_default());
        // The file on stdout when no OUT is given, so it can be redirected; the message and link beside it on stderr.
        match out {
            Some(path) => { std::fs::write(path, ydk)?; println!("{}: {message}\n{link}", path.display()); }
            None => { print!("{ydk}"); eprintln!("{message}\n{link}"); }
        }
        return Ok(());
    }
    show(a, &command, &result, None)
}

/// One admin operation, on the running server or on its stopped data folder.
fn call(a: &Args, op: &Op, game_dir: &std::path::Path) -> anyhow::Result<Value> {
    call_request(a, op, game_dir, &yo3_server::logins::new_token())
}

fn call_request(a: &Args, op: &Op, game_dir: &std::path::Path, request_id: &str) -> anyhow::Result<Value> {
    match live::running(&a.data_dir) {
        Some(server) => api::call_as_request(&server, op, &a.by, request_id),
        None => {
            if matches!(op, Op::Shutdown { .. } | Op::Kick { .. } | Op::Dev { .. }) { anyhow::bail!("no server is running on {}", a.data_dir.display()) }
            let _lock = if op.changes() { Some(yo3_server::store::lock(&a.data_dir)?) } else { None };
            yo3_server::store::initialize(&a.data_dir)?;
            if op.changes() { yo3_server::store::interrupt_effects(&a.data_dir)?; }
            let accounts = Directory::open(a.players.clone(), &a.data_dir.join("accounts.json"))?;
            let settings = offline_settings(&a.data_dir, game_dir, matches!(op, Op::Set { .. }))?;
            let offline = api::Api::new(Arc::new(Mutex::new(accounts)), Arc::new(settings), Some(a.data_dir.clone()), game_dir.to_path_buf(), "offline");
            offline.apply_request(op, &a.by, "offline", None, request_id)
        }
    }.map_err(anyhow::Error::msg)
}

/// Prints what an operation answered, as the host reads it.
fn show(a: &Args, command: &Admin, result: &Value, handed: Option<String>) -> anyhow::Result<()> {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    match command {
        Admin::Profile { output, .. } => {
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)] {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            options.open(output)?.write_all(profile(a, &text(&result["key"])).as_bytes())?;
        }
        Admin::Key { .. } | Admin::AddAccount { .. } => print_key(a, &text(&result["key"])),
        Admin::Share { .. } => {
            let name = result["settings"].as_array().into_iter().flatten().find(|r| r["name"] == "server-name").map(|r| text(&r["value"])).unwrap_or_default();
            let certificate = a.auth_cert.clone().unwrap_or_else(|| a.data_dir.join("server.crt"));
            let pem = std::fs::read(&certificate).map_err(|e| anyhow::anyhow!("{}: {e} (run init-auth first)", certificate.display()))?;
            let identity = yo3_tunnel::identity_from_pem(&pem)?;
            let host = a.advertise.as_deref().unwrap_or_default();
            let address = match host.parse::<IpAddr>() { Ok(IpAddr::V6(_)) => format!("[{host}]:{}", a.auth_port), _ => format!("{host}:{}", a.auth_port) };
            let mut invite = yo3_tunnel::invite::Invite::new(&address, &identity, &name)?;
            println!("Server: {}\nAddress: {}\nIdentity: {}\nInvite link: {}", invite.name, invite.address, invite.identity, invite.link());
            if let Some(code) = result["invite"]["code"].as_str() {
                println!("Invite code: {code} (one sign-up, for a week)");
                // The same link with the code in it: one friend's, which fills in their sign-up.
                invite.code = Some(code.to_owned());
                println!("Invite link for one friend: {}", invite.link());
            }
            println!("\nFriends paste the link in Desktop (Multiplayer, ⋯, Add a server), or sign up with it in a terminal (Scripts):\n  \
                play --register \"LINK\" USER --profile client.json");
            if result["invite"].is_null() { println!("Each friend also needs an invite code if registration is invite (the default): add --invite, or run invite.") }
        }
        Admin::Accounts => for account in result.as_array().into_iter().flatten() {
            let names: Vec<_> = account["players"].as_array().into_iter().flatten().map(|p| format!("{} (#{})", text(&p["name"]), p["player_id"])).collect();
            let country = Some(text(&account["country"])).filter(|c| !c.is_empty()).unwrap_or_else(|| "auto".into());
            let found_by = match (account["login"].as_str(), account["has_key"] == true) {
                (Some(user), _) => format!("User ID {user}\t{}", text(&account["role"])), (None, true) => "key".into(), (None, false) => "-".into() };
            println!("user {}\t{found_by}\tcountry {country}\t{}", account["user_id"], names.join(", "));
        },
        Admin::Codes => {
            let codes = result.as_array().cloned().unwrap_or_default();
            if codes.is_empty() { println!("no codes (add one with add-code)") }
            for c in codes {
                let used = c["claims"].as_array().map_or(0, Vec::len);
                let left = c["uses"].as_u64().map_or("unlimited".to_string(), |n| format!("{} of {n} left", n.saturating_sub(used as u64)));
                println!("{}\t{} BP\tused by {used} account(s)\t{left}", text(&c["code"]), c["bp"]);
                for claim in c["claims"].as_array().into_iter().flatten() {
                    let players: Vec<String> = claim["players"].as_array().into_iter().flatten().map(text).collect();
                    let at = claim["at"].as_str().unwrap_or("an unrecorded time");
                    println!("  claimed by user {} ({}) at {at}", claim["user_id"], players.join(", "));
                }
            }
        }
        Admin::ProblemReport { out: Some(file), .. } => {
            std::fs::write(file, result["message"].as_str().unwrap_or_default())?;
            println!("saved in {}", file.display());
        }
        Admin::Audit { .. } => {
            let rows = result["rows"].as_array().cloned().unwrap_or_default();
            if rows.is_empty() { println!("no changes yet") }
            for r in rows {
                let value = |v: &Value| if v.is_null() { String::new() } else { v.to_string() };
                let change = if r["before"].is_null() && r["after"].is_null() { String::new() } else { format!("\t{} -> {}", value(&r["before"]), value(&r["after"])) };
                println!("{}\t{} ({})\t{}\t{}{change}", text(&r["at"]), text(&r["actor"]), text(&r["origin"]), text(&r["op"]), text(&r["target"]));
            }
        }
        _ => {
            if let Some(handed) = handed { println!("{handed}") }
            match result["message"].as_str() { Some(m) => println!("{m}"), None => println!("{}", serde_json::to_string_pretty(result)?) }
        }
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let matches = Args::command().get_matches();
    let mut a = Args::from_arg_matches(&matches)?;
    let engine = apply_file(&mut a, &matches)?;
    if let Some(engine) = engine {
        // SAFETY: no other thread runs yet (the async runtime starts below); the engine is found through YO3_ENGINE.
        unsafe { std::env::set_var("YO3_ENGINE", engine) }
    }
    tokio::runtime::Builder::new_multi_thread().enable_all().build()?.block_on(run(a))
}

async fn run(mut a: Args) -> anyhow::Result<()> {
    let log = if a.admin.is_none() { Some(yo3_tunnel::diagnostics::Session::start(&a.diagnostics_dir.clone().unwrap_or_else(|| a.log_dir.join("sessions")), "server", a.diagnostic_parent.clone())?) } else { None };
    let writer = log.clone();
    if let Some(log) = &log { yo3_tunnel::diagnostics::set_current(log.clone()) }
    let color = yo3_tunnel::diagnostics::console_color();
    // The console (and the dashboard's recent lines) in readable text; the session log in yo3-log/1 (docs/logs.md).
    {
        use tracing_subscriber::layer::SubscriberExt;
        use tracing_subscriber::util::SubscriberInitExt;
        let console = tracing_subscriber::fmt::layer().with_target(false).with_ansi(false)
            .with_writer(move || yo3_server::recent::Tee::new(yo3_tunnel::diagnostics::ConsoleWriter::new(None).colored(color)));
        tracing_subscriber::registry()
            .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
            .with(console)
            .with(writer.map(yo3_server::log::SessionLayer))
            .init();
    }
    if let Some(command) = a.admin.take() {
        let game_dir = a.game_dir.clone().unwrap_or_else(yo3_data::default_game_dir);
        if let Admin::BootstrapAdmin { user } = command {
            let mut password=String::new();std::io::stdin().take(128).read_to_string(&mut password)?;
            let created=yo3_server::bootstrap::admin(&a.data_dir,&user,password.trim_end_matches(['\r','\n']).into()).await?;
            println!("Initial administrator: {}",if created {"created"} else {"already provisioned; unchanged"});
            return Ok(())
        }
        return admin(&a, command, game_dir);
    }
    // Held until the server ends: a second server on this folder is refused before it renews or reads anything.
    let _lock = yo3_server::store::lock(&a.data_dir).inspect_err(|e| tracing::error!("Server startup failed: {e}"))?;
    if a.auth_cert.is_none() && a.auth_key.is_none() {
        yo3_server::auth::renew_on_start(&a.data_dir);
    }
    let cfg = Config {
        tls: yo3_server::auth::TlsConfig { port: a.auth_port,
            certificate: a.auth_cert.unwrap_or_else(|| a.data_dir.join("server.crt")),
            private_key: a.auth_key.unwrap_or_else(|| a.data_dir.join("server.key")) },
        bind: a.bind,
        advertise: a.advertise,
        http_port: a.http_port,
        dashboard_port: a.dashboard_port, dashboard_socket: a.dashboard_socket, dashboard_origin: a.dashboard_origin,
        staff_mfa: a.staff_mfa, dashboard_public_backups: a.dashboard_public_backups,
        dashboard_files: a.dashboard_files.or_else(yo3_server::dashboard_files::beside_program),
        game_dir: a.game_dir.unwrap_or_else(yo3_data::default_game_dir),
        allow_missing_game_data: false,
        log_dir: a.log_dir,
        packet_logging: !a.no_packet_log, packet_traces: !a.no_packet_trace, diagnostic_id: log.as_ref().map(|l| l.id()),
        players: a.players,
        duel_lp: a.duel_lp,
        duel_regulation: a.duel_regulation,
        duel_deck: a.duel_deck,
        duel_extra: a.duel_extra,
        duel_tag: a.duel_tag,
        duel_field: a.duel_field.as_deref().map(yo3_server::engine::Spawn::parse_list).transpose().map_err(|e| anyhow::anyhow!("--duel-field: {e}"))?,
        duel_replay: a.duel_replay.as_deref().map(yo3_server::recordings::Recorded::load).transpose()
            .map_err(|e| anyhow::anyhow!("--duel-replay: {e}"))?.map(std::sync::Arc::new),
        duel_time: a.duel_time.map(|t| (t.first().copied().unwrap_or(0), t.get(1).copied().unwrap_or(0))),
        data_dir: Some(a.data_dir),
        idle_timeout: yo3_server::IDLE_TIMEOUT,
        engine_problem: None,
        duel_check: a.duel_check,
        settings: vec![],
        identity_check: yo3_server::IDENTITY_CHECK,
        owned: a.owned,
    };
    let mut running = match start(cfg).await { Ok(running) => running, Err(error) => { tracing::error!("Server startup failed: {error:#}"); return Err(error) } };
    if a.owned {
        // Standard input stays open while the owning launcher lives; end of input means it has gone.
        let owner_gone = async {
            let _ = tokio::task::spawn_blocking(|| { let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink()); }).await;
        };
        running.exit_when_idle_without_owner(owner_gone, std::time::Duration::from_secs(a.owned_idle));
    }
    // SIGTERM (a service manager, `docker stop`) and Ctrl+C stop the server gracefully, as `yo3-server stop` does.
    let stop = running.stopper();
    tokio::spawn(async move {
        stop_signal().await;
        tracing::info!("stop signal received");
        stop.send_replace(true);
    });
    running.wait().await;
    tracing::info!("stopped");
    Ok(())
}

/// Ctrl+C, or on Unix SIGTERM.
async fn stop_signal() {
    #[cfg(unix)]
    {
        let Ok(mut term) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) else {
            let _ = tokio::signal::ctrl_c().await;
            return;
        };
        tokio::select! { _ = tokio::signal::ctrl_c() => {}, _ = term.recv() => {} }
    }
    #[cfg(not(unix))]
    let _ = tokio::signal::ctrl_c().await;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dashboard_port_comes_from_toml_unless_the_cli_overrides_it() {
        let dir = std::env::temp_dir().join(format!("yo3-dashboard-config-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("server.toml");
        std::fs::write(&file, "bind = \"0.0.0.0\"\nhttp_port = 18080\ndashboard_port = 18081\n").unwrap();
        for (flags, expected) in [(vec![], 18081), (vec!["--dashboard-port", "18082"], 18082), (vec!["--dashboard-port", "0"], 0)] {
            let args: Vec<std::ffi::OsString> = ["yo3-server".into(), "--config".into(), file.clone().into_os_string()].into_iter()
                .chain(flags.into_iter().map(Into::into)).collect();
            let matches = Args::command().try_get_matches_from(args).unwrap();
            let mut args = Args::from_arg_matches(&matches).unwrap();
            apply_file(&mut args, &matches).unwrap();
            assert_eq!(args.dashboard_port, Some(expected));
            assert_eq!(args.http_port, 18080);
            assert_eq!(args.bind.to_string(), "0.0.0.0", "game bind is independent from web listeners");
        }
        std::fs::write(&file, "dashboard_bind = \"0.0.0.0\"\n").unwrap();
        assert!(yo3_server::config::FileConfig::read(&file).is_err(), "no public dashboard configuration before the MFA gate");
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn staff_mfa_is_required_unless_the_host_sets_the_transition_policy() {
        use yo3_server::staff_mfa::StaffMfaPolicy;
        let dir = std::env::temp_dir().join(format!("yo3-staff-mfa-config-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("server.toml");
        let parse = |flags: Vec<&str>| {
            let args: Vec<std::ffi::OsString> = ["yo3-server".into(), "--config".into(), file.clone().into_os_string()].into_iter()
                .chain(flags.into_iter().map(Into::into)).collect();
            let matches = Args::command().try_get_matches_from(args).unwrap();
            let mut args = Args::from_arg_matches(&matches).unwrap();
            apply_file(&mut args, &matches).unwrap();
            (args.staff_mfa, args.dashboard_public_backups)
        };
        std::fs::write(&file, "http_port = 18080\n").unwrap();
        assert_eq!(parse(vec![]), (StaffMfaPolicy::Required, false), "safe defaults");
        std::fs::write(&file, "staff_mfa = \"optional\"\ndashboard_public_backups = true\n").unwrap();
        assert_eq!(parse(vec![]), (StaffMfaPolicy::Optional, true));
        assert_eq!(parse(vec!["--staff-mfa", "required"]).0, StaffMfaPolicy::Required, "a flag wins over the file");
        std::fs::write(&file, "staff_mfa = \"off\"\n").unwrap();
        assert!(yo3_server::config::FileConfig::read(&file).is_err(), "no way to turn it off");
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn an_ipv6_profile_has_a_bracketed_address_and_an_unbracketed_certificate_name() {
        let args = <Args as clap::Parser>::try_parse_from(["yo3-server", "--advertise", "::1"]).unwrap();
        let p: serde_json::Value = serde_json::from_str(&profile(&args, "private-test-key")).unwrap();
        assert_eq!(p["server"], "[::1]:7443");
        assert_eq!(p["server_name"], "::1");
    }
}
