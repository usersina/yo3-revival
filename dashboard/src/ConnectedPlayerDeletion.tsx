import { useState } from 'react'
import type { FormEvent } from 'react'
import { useQueryClient } from '@tanstack/react-query'
import { LoaderCircle, Trash2 } from 'lucide-react'
import { z } from 'zod'
import { Input } from './components/form-controls'
import { Button, Field, Modal } from './components/ui'
import {
  getGetAccountQueryKey,
  getGetStaffSessionQueryKey,
  getListAccountsQueryKey,
  useDeletePlayer,
} from './api/generated/http/client'
import type { DeletePlayerMutationVariables } from './api/generated/http/client'
import type { DeletePlayerResponse, StaffSession } from './api/generated/http/models'
import { DeletePlayerHeader, DeletePlayerRequest } from './api/generated/validation/schemas'
import { ApiHttpError } from './api/transport'

const pendingSchema = z.object({ data: DeletePlayerRequest, headers: DeletePlayerHeader })
export type PlayerDeletionTarget = {
  user_id: number
  player_id: number
  /** Unknown when a saved request is resumed after a reload. */
  name?: string
  online?: boolean
}

/** Deletes one player of an account, confirmed by typing the player's number. */
export function ConnectedPlayerDeletion({
  session,
  target,
  onChange,
}: {
  session: StaffSession
  target: PlayerDeletionTarget | null
  onChange: (target: PlayerDeletionTarget | null) => void
}) {
  const client = useQueryClient()
  const key = `yo3:pending-player-deletion:${session.user_id}`
  const [initial] = useState(() => {
    try {
      const raw = sessionStorage.getItem(key)
      return { pending: raw ? pendingSchema.parse(JSON.parse(raw)) : null, error: '' }
    } catch {
      return {
        pending: null,
        error:
          'Could not restore a deletion request. Check the audit log before deleting another player.',
      }
    }
  })
  const [pending, setPending] = useState<DeletePlayerMutationVariables | null>(initial.pending)
  const [storageError, setStorageError] = useState(initial.error)
  const [confirmation, setConfirmation] = useState('')
  const [result, setResult] = useState<DeletePlayerResponse | null>(null)
  const [failure, setFailure] = useState('')
  const [refused, setRefused] = useState(false)
  const playerId = pending?.data.player_id ?? target?.player_id
  const label =
    target?.name && target.player_id === playerId ? target.name : `player #${playerId ?? ''}`

  function clearIntent() {
    try {
      sessionStorage.removeItem(key)
      setPending(null)
      return true
    } catch {
      setStorageError('Could not clear this request. No new deletion was sent.')
      return false
    }
  }
  const mutation = useDeletePlayer({
    mutation: {
      onSuccess: (value) => {
        setResult(value)
        setFailure('')
        setRefused(false)
        if (value.disconnect !== 'pending' && value.disconnect !== 'interrupted') clearIntent()
        void client.invalidateQueries({ queryKey: getListAccountsQueryKey() })
        void client.invalidateQueries({ queryKey: getGetAccountQueryKey(value.result.user_id) })
      },
      onError: (error) => {
        setFailure(
          error instanceof ApiHttpError
            ? error.message
            : 'Could not confirm deletion. Retry this same request to find out what happened.',
        )
        setRefused(
          error instanceof ApiHttpError && [400, 404, 409, 413, 415].includes(error.status),
        )
        if (error instanceof ApiHttpError && [401, 403].includes(error.status))
          void client.invalidateQueries({ queryKey: getGetStaffSessionQueryKey() })
      },
    },
  })
  const busy = mutation.isPending
  const uncertain = result?.disconnect === 'pending' || result?.disconnect === 'interrupted'

  function close() {
    // A refused request changed nothing: closing forgets it, so another player can be deleted.
    if (busy || ((result || refused) && !clearIntent())) return
    setResult(null)
    setFailure('')
    setRefused(false)
    setConfirmation('')
    mutation.reset()
    onChange(null)
  }
  function submit(event: FormEvent) {
    event.preventDefault()
    if (busy || result || storageError || refused || session.role !== 'admin') return
    let variables = pending
    if (!variables) {
      if (!target || confirmation !== String(target.player_id)) return
      variables = {
        data: {
          user_id: target.user_id,
          player_id: target.player_id,
          confirm_player_id: Number(confirmation),
        },
        headers: { 'Idempotency-Key': crypto.randomUUID() },
      }
      try {
        sessionStorage.setItem(key, JSON.stringify(variables))
        setPending(variables)
      } catch {
        setStorageError('Could not retain this request safely. No deletion was sent.')
        return
      }
    }
    setFailure('')
    mutation.mutate(variables)
  }

  return (
    <>
      {pending && target === null && (
        <Button onClick={() => onChange(pending.data)}>
          <Trash2 size={15} /> Resume player deletion
        </Button>
      )}
      {storageError && target === null && (
        <p role="alert" className="connected-error">
          {storageError}
        </p>
      )}
      <Modal
        open={target !== null}
        onOpenChange={(open) => {
          if (!open) close()
        }}
        title={`Delete ${label}`}
        description={`Player #${playerId ?? ''} of account #${pending?.data.user_id ?? target?.user_id ?? ''}. This cannot be undone.`}
      >
        <form id="connected-player-deletion" onSubmit={submit} className="modal-body">
          {result ? (
            <>
              <p role="status" className="inline-notice notice-success">
                {result.result.message}
              </p>
              {result.disconnect === 'completed' && <p>The account’s game was disconnected.</p>}
              {uncertain && (
                <p role="alert" className="inline-notice notice-warning">
                  The player is deleted. Whether their game was disconnected could not be confirmed.
                  Check current sessions; retrying this request only checks the saved outcome.
                </p>
              )}
            </>
          ) : pending ? (
            !refused && (
              <p className="inline-notice notice-warning">
                Deletion of player #{pending.data.player_id} needs confirmation from the server.
                Retry this same request, even if the player has disappeared from the account.
              </p>
            )
          ) : (
            <>
              <p>
                <strong>{label}</strong> loses all of their cards, decks, items and titles, friends,
                mail (sent and received), card rentals, duel record, duel logs and event entries.
                Events they host are cancelled, and a team they lead is disbanded.
              </p>
              <p>
                The account keeps its BP and its other players. Deck files already on the player’s
                PC stay there, and backups may retain older data.
              </p>
              {target?.online && (
                <p role="alert" className="inline-notice notice-warning">
                  {label} is online. Their game will be disconnected, and a duel in progress is
                  lost.
                </p>
              )}
              <Field label={`Type ${playerId} to confirm deletion`} id="delete-player-confirm">
                <Input
                  id="delete-player-confirm"
                  inputMode="numeric"
                  autoComplete="off"
                  value={confirmation}
                  onChange={(e) => setConfirmation(e.target.value)}
                  disabled={busy || session.role !== 'admin'}
                />
              </Field>
            </>
          )}
          {session.role !== 'admin' && (
            <p role="alert" className="connected-error">
              Only an administrator can delete players.
            </p>
          )}
          {storageError && (
            <p role="alert" className="connected-error">
              {storageError}
            </p>
          )}
          {failure && (
            <p role="alert" className="connected-error">
              {failure}
            </p>
          )}
        </form>
        <div className="modal-actions">
          <Button onClick={close} disabled={busy}>
            {result ? 'Done' : refused ? 'Close' : 'Cancel'}
          </Button>
          {uncertain && pending && (
            <Button onClick={() => mutation.mutate(pending)} disabled={busy}>
              Check outcome
            </Button>
          )}
          {!result && !refused && (
            <Button
              form="connected-player-deletion"
              type="submit"
              variant="danger"
              disabled={
                busy ||
                Boolean(storageError) ||
                session.role !== 'admin' ||
                (!pending && confirmation !== String(playerId))
              }
            >
              {busy ? (
                <>
                  <LoaderCircle size={16} className="spin" /> Deleting…
                </>
              ) : pending ? (
                'Retry same deletion'
              ) : (
                <>
                  <Trash2 size={16} /> Delete player permanently
                </>
              )}
            </Button>
          )}
        </div>
      </Modal>
    </>
  )
}
