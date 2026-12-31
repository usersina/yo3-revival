//! Staff deleting one player of an account: everything kept for them goes in one transaction, as an account's deletion
//! (`deletion.rs`), before anybody is told or disconnected. The account, its other players and what staff did about it stay.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use utoipa::ToSchema;

use super::{Actor, Api, MutationError, MutationErrorCode, Op, mutation::{fingerprint, validate_id}};
use crate::{accounts::Directory, front::Hub, lock::Locked, logins::Role, store::{self, AuditRow, EffectState, Receipt}};

const OPERATION: &str = "delete-player";

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DeletePlayerRequest {
    #[schema(maximum = 4294967295_u32)] pub user_id: u32,
    #[schema(maximum = 4294967295_u32)] pub player_id: u32,
    /// Must match player_id. The dashboard asks the administrator to type this player number.
    #[schema(maximum = 4294967295_u32)] pub confirm_player_id: u32,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct DeletePlayerResult {
    #[schema(maximum = 4294967295_u32)] pub user_id: u32,
    #[schema(maximum = 4294967295_u32)] pub player_id: u32,
    pub request_id: String, pub message: String,
}
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct DeletePlayerResponse {
    pub result: DeletePlayerResult,
    /// Null: the account's game was left alone (none running, or another of its players is playing).
    pub disconnect: Option<EffectState>,
}

#[derive(Serialize)]
enum Input { Numeric(DeletePlayerRequest), Named(Op) }
impl Input {
    /// The account and the player it names.
    fn resolve(&self, d: &Directory) -> Result<(u32, u32), MutationError> {
        match self {
            Self::Numeric(r) if r.player_id != r.confirm_player_id => Err(invalid("Type the matching player number to confirm deletion.")),
            Self::Numeric(r) => Ok((r.user_id, r.player_id)),
            Self::Named(Op::DeletePlayer { player }) => {
                let id = d.player_id_named(player).ok_or_else(missing)?;
                Ok((d.user_of_player(id).ok_or_else(missing)?, id))
            }
            Self::Named(_) => Err(invalid("Unsupported deletion.")),
        }
    }
}
fn invalid(why: &str) -> MutationError { MutationError::new(MutationErrorCode::InvalidRequest, why) }
fn missing() -> MutationError { MutationError::new(MutationErrorCode::NotFound, "The account or player no longer exists.") }

impl Api {
    pub fn delete_player(&self, request: &DeletePlayerRequest, id: &str, actor: Actor<'_>, origin: &str) -> Result<DeletePlayerResponse, MutationError> {
        self.remove_player(&Input::Numeric(request.clone()), id, actor, origin)
    }

    pub(super) fn named_player_deletion(&self, op: &Op, id: &str, actor: Actor<'_>, origin: &str) -> Result<Value, MutationError> {
        let done = self.remove_player(&Input::Named(op.clone()), id, actor, origin)?;
        let mut value = json!(done.result);
        value["disconnect"] = json!(done.disconnect);
        value["message"] = json!(format!("{} is deleted.{}", op.target(), match done.disconnect {
            Some(EffectState::Completed) => " Their game was disconnected.",
            Some(_) => " Disconnect outcome unknown; inspect current sessions.",
            None => "",
        }));
        Ok(value)
    }

    fn remove_player(&self, input: &Input, id: &str, actor: Actor<'_>, origin: &str) -> Result<DeletePlayerResponse, MutationError> {
        validate_id(id)?;
        // Same lock order as duel payments and an account's deletion: Hub, accounts, database; kept through publication.
        let hub = self.hub.as_ref().map(|h| h.locked());
        let mut d = self.accounts.locked();
        let identity = actor.resolve(&d, Role::Admin)?;
        let hash = fingerprint(input)?;
        if let Some(result) = self.replay::<DeletePlayerResult>(&identity.scope, id, OPERATION, &hash)? {
            return Ok(DeletePlayerResponse { result, disconnect: self.disconnect_state(&identity.scope, id)? });
        }
        let (user, player) = input.resolve(&d)?;
        let account = d.account_of(user).ok_or_else(missing)?;
        let name = account.players.iter().find(|p| p.player_id == player).ok_or_else(missing)?.name.clone();
        // The game's own rule (Select Player's delete, 0x1F4B).
        if account.players.len() == 1 {
            return Err(invalid("This is the account's last player, and an account keeps at least one. Add another player first, rename this one, or delete the account."));
        }
        let mut next = d.prepare_delete_player(user, player).map_err(|_| missing())?;
        // The game runs one player at a time: another of the account's plays on undisturbed.
        let other_plays = hub.as_ref().is_some_and(|h| account.players.iter().any(|p| p.player_id != player && h.is_online(p.player_id)));
        let disconnect = !other_plays && self.sessions.as_ref().is_some_and(|s| s.locked().signed_in(user));
        let stored = match (&hub, &self.data_dir) {
            (None, Some(dir)) => Some(std::sync::Mutex::new(Hub::deletion_data(dir).map_err(MutationError::persistence)?)),
            _ => None,
        };
        let mut hub = hub.or_else(|| stored.as_ref().map(|h| h.locked()));
        let ids = [player];
        let cleanup = hub.as_ref().map(|h| h.prepare_account_deletion(&ids));

        let result = DeletePlayerResult { user_id: user, player_id: player, request_id: id.into(),
            message: format!("Player #{player} of account #{user} was deleted. Backups and exported logs may retain older data.") };
        // Named by the account in the details, so deleting the account later also removes this row.
        let label = d.login_by_id(user).map_or_else(|| format!("#{user}"), |l| l.user.clone());
        let row = AuditRow { at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true), actor: identity.by, origin: origin.into(),
            op: OPERATION.into(), target: format!("#{user}"), before: Some(json!(name)), after: None,
            detail: Some(json!({ "who": label, "user_id": user, "player_id": player, "request_id": id, "receipt_actor": identity.scope,
                "disconnect": disconnect.then_some(EffectState::Pending) })) };
        let receipt = Receipt { operation: OPERATION.into(), input: hash, result: json!(result) };
        let key = (identity.scope.clone(), id.to_string());
        match &self.data_dir {
            Some(dir) => store::together(dir, || {
                next.persist()?;
                if let (Some(cleanup), Some(hub)) = (&cleanup, &hub) { cleanup.persist(hub)?; }
                // Reports and the audit log stay: they are about the account, which is still here.
                store::delete_duel_logs_of(dir, &ids)?;
                crate::card_tags::forget(dir, &ids)?;
                crate::official::forget(dir, &ids)?;
                crate::championship::forget(dir, &ids)?;
                store::audit(dir, &row)?;
                store::put_receipt(dir, &identity.scope, id, &receipt)?;
                if disconnect { store::put_effect(dir, &identity.scope, id, user)?; }
                Ok(())
            }).map_err(MutationError::persistence)?,
            None => {
                self.memory.locked().push(row);
                self.receipts.locked().insert(key.clone(), receipt);
                if disconnect { self.effects.locked().insert(key, EffectState::Pending); }
            }
        }
        *d = next;
        if let (Some(hub), Some(cleanup)) = (hub.as_mut(), cleanup) { hub.publish_account_deletion(cleanup); }
        if disconnect { self.end_sessions(user, &identity.scope, id); }
        Ok(DeletePlayerResponse { result, disconnect: self.disconnect_state(&identity.scope, id)? })
    }
}
