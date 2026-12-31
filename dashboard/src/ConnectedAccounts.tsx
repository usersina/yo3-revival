import { SelectControl, SelectOption, Input } from './components/form-controls'
import { useState } from 'react'
import type { FormEvent } from 'react'
import { Link, useNavigate } from 'react-router-dom'
import { useQueryClient } from '@tanstack/react-query'
import { Coins, LoaderCircle, LogOut, ShieldCheck } from 'lucide-react'
import { z } from 'zod'
import {
  Badge,
  Button,
  Field,
  Modal,
  PageHeading,
  Panel,
  SearchField,
  Refresh,
  When,
} from './components/ui'
import {
  getGetStaffSessionQueryKey,
  getGetAccountQueryKey,
  getListAccountsQueryKey,
  useGiveBp,
  useListAccounts,
  useSignOutStaff,
} from './api/generated/http/client'
import type { GiveBpMutationVariables } from './api/generated/http/client'
import type { AccountSummary, StaffSession } from './api/generated/http/models'
import { GiveBpHeader, GiveBpByIdRequest } from './api/generated/validation/schemas'
import { ApiHttpError, setCsrfToken } from './api/transport'
import { ConnectedAccountDialog } from './ConnectedAccountDialog'
import { navigation } from './navigation'
import { ConnectedModeration } from './ConnectedModeration'
import { ConnectedDeletion } from './ConnectedDeletion'
import { ConnectedPlayerDeletion } from './ConnectedPlayerDeletion'
import type { PlayerDeletionTarget } from './ConnectedPlayerDeletion'
import { ConnectedSettings } from './ConnectedSettings'
import { ConnectedServer } from './ConnectedServer'
import { ConnectedAudit } from './ConnectedAudit'
import { ConnectedLogs } from './ConnectedLogs'
import { ConnectedBackups } from './ConnectedBackups'
import { ConnectedCodes } from './ConnectedCodes'
import { ConnectedInvites } from './ConnectedInvites'
import { ConnectedGifts } from './ConnectedGifts'
import type { GiftTarget } from './ConnectedGifts'
import { ConnectedKeys } from './ConnectedKeys'
import type { KeyAction } from './ConnectedKeys'
import { ConnectedCredentials } from './ConnectedCredentials'
import type { CredentialAction } from './ConnectedCredentials'

const pendingSchema = z.object({ data: GiveBpByIdRequest, headers: GiveBpHeader })

const standingLabel = {
  active: 'Active',
  restricted: 'Restricted',
  banned: 'Banned',
  key: 'Key account',
}
const sanction = (a: AccountSummary) =>
  a.standing && a.standing.kind !== 'active' ? a.standing : undefined
const sanctioned = (a: AccountSummary) => Boolean(sanction(a) || a.muted)
const reasons = (a: AccountSummary) =>
  [sanction(a)?.reason, a.muted?.reason].filter(Boolean).join(' · ')
function until(a: AccountSummary) {
  const ends = [sanction(a), a.muted].filter((x) => x != null)
  if (!ends.length) return '—'
  return ends.map((x, i) => (
    <span className="block" key={i}>
      {x.until ? <When at={x.until} /> : 'Until lifted'}
    </span>
  ))
}

function errorText(error: unknown) {
  return error instanceof ApiHttpError
    ? error.message
    : 'Could not reach the server. Check that it is running, then try again.'
}

export default function ConnectedAccounts({
  session,
  full = true,
  moderation = false,
  accountId,
}: {
  session: StaffSession
  full?: boolean
  /** The Moderation page: the same accounts, those with a sanction first. */
  moderation?: boolean
  accountId?: string
}) {
  const client = useQueryClient()
  const [query, setQuery] = useState('')
  const [standingFilter, setStandingFilter] = useState(moderation ? 'sanctioned' : 'all')
  const [deletionId, setDeletionId] = useState<number | null>(null)
  const [playerDeletion, setPlayerDeletion] = useState<PlayerDeletionTarget | null>(null)
  const [moderationId, setModerationId] = useState<number | null>(null)
  const navigate = useNavigate()
  const rawAccount = accountId ?? null
  const accountPage = !full && accountId !== undefined
  const [integrationDetailId, setIntegrationDetailId] = useState<number | null>(null)
  const linkedDetailId =
    rawAccount && /^[1-9][0-9]{0,9}$/.test(rawAccount) && Number(rawAccount) <= 4294967295
      ? Number(rawAccount)
      : null
  const detailId = full ? integrationDetailId : linkedDetailId
  const accounts = useListAccounts({ query: { enabled: !accountPage } })
  function setDetailId(value: number | null) {
    if (full) {
      setIntegrationDetailId(value)
      return
    }
    void navigate(value === null ? '/accounts' : `/accounts/${value}`)
  }
  const [giftTarget, setGiftTarget] = useState<GiftTarget | null>(null)
  const [keyAction, setKeyAction] = useState<KeyAction | null>(null)
  const [credentialAction, setCredentialAction] = useState<CredentialAction | null>(null)
  const [selected, setSelected] = useState<{ user_id: number } | null>(null)
  const [amount, setAmount] = useState('500')
  const [notice, setNotice] = useState('')
  const storageKey = `yo3:pending-grant:${session.user_id}`
  const [stored, setStored] = useState<{
    intent: GiveBpMutationVariables | null
    error: string | null
  }>(() => {
    try {
      const raw = sessionStorage.getItem(storageKey)
      return { intent: raw ? pendingSchema.parse(JSON.parse(raw)) : null, error: null }
    } catch {
      return {
        intent: null,
        error:
          'Could not restore a previous grant. Review the server audit log before starting another.',
      }
    }
  })
  const [open, setOpen] = useState(false)
  const grant = useGiveBp({
    mutation: {
      onError: (error) => {
        // Auth/CSRF refusals precede receipt lookup: an earlier attempt may already have committed.
        if (error instanceof ApiHttpError && [401, 403].includes(error.status)) {
          void client.invalidateQueries({ queryKey: getGetStaffSessionQueryKey() })
        }
        if (error instanceof ApiHttpError && [400, 404, 409, 413, 415].includes(error.status)) {
          try {
            sessionStorage.removeItem(storageKey)
            setStored({ intent: null, error: null })
          } catch {
            setStored((previous) => ({
              ...previous,
              error: 'Could not clear this refused request. Reload before starting another grant.',
            }))
          }
        }
      },
      onSuccess: (_result, variables) => {
        // Keep the receipt key until the server confirms the response, including after a reload.
        try {
          sessionStorage.removeItem(storageKey)
          setStored({ intent: null, error: null })
        } catch {
          setStored((previous) => ({
            ...previous,
            error:
              'BP added, but this browser could not clear the saved request. Reload to confirm it again safely.',
          }))
        }
        setNotice('BP added. The balance, D-Mail and audit log were saved together.')
        void client.invalidateQueries({ queryKey: getGetAccountQueryKey(variables.data.user_id) })
        setOpen(false)
        void client.invalidateQueries({ queryKey: getListAccountsQueryKey() })
      },
    },
  })
  const signOut = useSignOutStaff({
    mutation: {
      onSuccess: () => {
        setCsrfToken(undefined)
        void client.resetQueries()
      },
    },
  })
  const validAmount = GiveBpByIdRequest.safeParse({
    user_id: selected?.user_id ?? 0,
    amount: Number(amount),
  }).success
  function submit(event: FormEvent) {
    event.preventDefault()
    if (grant.isPending || session.role !== 'admin' || stored.error) return
    let intent = stored.intent
    if (!intent) {
      if (!selected || !validAmount) return
      intent = {
        data: { user_id: selected.user_id, amount: Number(amount) },
        headers: { 'Idempotency-Key': crypto.randomUUID() },
      }
      try {
        sessionStorage.setItem(storageKey, JSON.stringify(intent))
      } catch {
        setStored({
          intent: null,
          error:
            'This browser could not retain the request ID. Enable session storage before giving BP.',
        })
        return
      }
      setStored({ intent, error: null })
    }
    grant.mutate(intent)
  }
  const actionControls = (
    <>
      <ConnectedDeletion session={session} userId={deletionId} onChange={setDeletionId} />
      <ConnectedPlayerDeletion
        session={session}
        target={playerDeletion}
        onChange={setPlayerDeletion}
      />
      <ConnectedModeration session={session} userId={moderationId} onChange={setModerationId} />
      <ConnectedGifts session={session} target={giftTarget} onChange={setGiftTarget} />
      <ConnectedKeys
        showCreate={!accountPage && !moderation}
        session={session}
        action={keyAction}
        onChange={setKeyAction}
      />
      <ConnectedCredentials
        key={`${session.user_id}:${credentialAction?.kind ?? 'closed'}:${credentialAction?.kind === 'reset_password' ? credentialAction.user_id : ''}`}
        showCreate={!accountPage && !moderation}
        session={session}
        action={credentialAction}
        onChange={setCredentialAction}
      />
    </>
  )
  if (accounts.error instanceof ApiHttpError && accounts.error.status === 401)
    return (
      <Panel title="Session ended" description="Returning to sign-in…">
        <p role="status">Your session has ended.</p>
      </Panel>
    )
  const filtered = accounts.data?.accounts.filter(
    (a) =>
      `${a.login ?? ''} ${a.user_id} ${a.players.map((p) => p.name).join(' ')}`
        .toLowerCase()
        .includes(query.trim().toLowerCase()) &&
      (standingFilter === 'all' ||
        (standingFilter === 'sanctioned'
          ? sanctioned(a)
          : standingFilter === 'muted'
            ? a.muted != null
            : a.standing?.kind === standingFilter)),
  )
  const filtering = Boolean(query) || standingFilter !== 'all'
  const page = navigation.find((item) => item.path === (moderation ? '/moderation' : '/accounts'))!
  function giveBp(account: { user_id: number }) {
    setSelected(account)
    setAmount('500')
    setNotice('')
    grant.reset()
    setOpen(true)
  }
  return (
    <>
      {!accountPage && (
        <PageHeading
          icon={page.icon}
          title={page.label}
          description={page.description}
          action={
            full && (
              <Button
                onClick={() =>
                  signOut.mutate({ headers: { 'Idempotency-Key': crypto.randomUUID() } })
                }
                disabled={signOut.isPending || grant.isPending}
              >
                <LogOut size={16} />
                {signOut.isPending ? 'Signing out…' : 'Sign out'}
              </Button>
            )
          }
        />
      )}
      {signOut.error && (
        <p className="connected-error" role="alert">
          {errorText(signOut.error)}
        </p>
      )}
      {!full && rawAccount !== null && detailId === null && (
        <p role="alert" className="connected-error">
          This account link is invalid. <Link to="/accounts">Back to accounts</Link>.
        </p>
      )}
      {notice && (
        <p className="inline-notice notice-success" role="status">
          {notice}
        </p>
      )}
      {stored.error && (
        <p className="connected-error" role="alert">
          {stored.error}
        </p>
      )}
      {stored.intent && (
        <div className="inline-notice notice-warning">
          <div>
            <strong>Unconfirmed grant</strong>
            <p>
              {stored.intent.data.amount.toLocaleString()} BP to account #
              {stored.intent.data.user_id}. Confirm this request before creating another.
            </p>
          </div>
          <Button onClick={() => setOpen(true)}>Resume grant</Button>
        </div>
      )}
      {full && <ConnectedServer session={session} />}
      {!accountPage && (
        <Panel>
          <div className="table-toolbar accounts-toolbar">
            <SearchField
              label="Search accounts"
              placeholder="User ID or player name…"
              value={query}
              onChange={setQuery}
            />
            <Field id="accounts-standing-filter" label="Standing">
              <SelectControl
                id="accounts-standing-filter"
                value={standingFilter}
                onValueChange={(value) => setStandingFilter(value)}
              >
                {moderation && <SelectOption value="sanctioned">Any sanction</SelectOption>}
                <SelectOption value="all">All accounts</SelectOption>
                <SelectOption value="banned">Banned</SelectOption>
                <SelectOption value="restricted">Restricted</SelectOption>
                <SelectOption value="muted">Muted</SelectOption>
              </SelectControl>
            </Field>
            <div className="action-group">
              {actionControls}
              <Refresh
                label="Refresh"
                checkedAt={
                  accounts.dataUpdatedAt
                    ? new Date(accounts.dataUpdatedAt).toISOString()
                    : undefined
                }
                busy={accounts.isFetching}
                onClick={() => void accounts.refetch()}
              />
            </div>
          </div>
          {accounts.isPending && (
            <p className="connected-state" role="status">
              <LoaderCircle size={17} className="animate-spin" /> Loading accounts…
            </p>
          )}
          {accounts.error && (
            <p role="alert" className="connected-error">
              {errorText(accounts.error)} The list could not be refreshed.
            </p>
          )}
          {filtered && (
            <div className="table-scroll" role="region" aria-label="Accounts table" tabIndex={0}>
              <table className="responsive-table">
                <thead>
                  <tr>
                    <th scope="col">Account</th>
                    <th scope="col">Players</th>
                    {!moderation && <th scope="col">Role</th>}
                    <th scope="col">Standing</th>
                    {moderation ? (
                      <th scope="col">Until</th>
                    ) : (
                      <th scope="col" className="numeric">
                        Balance
                      </th>
                    )}
                    <th scope="col">
                      <span className="sr-only">Actions</span>
                    </th>
                  </tr>
                </thead>
                <tbody>
                  {filtered.map((account) => {
                    const name = account.login ?? `#${account.user_id}`
                    return (
                      <tr key={account.user_id} className="linked-row">
                        <td className="row-heading">
                          {full ? (
                            <button
                              type="button"
                              className="row-link"
                              aria-label={`View account ${name}`}
                              onClick={() => setDetailId(account.user_id)}
                            >
                              {name}
                            </button>
                          ) : (
                            <Link
                              className="row-link"
                              aria-label={`View account ${name}`}
                              to={`/accounts/${account.user_id}`}
                            >
                              {name}
                            </Link>
                          )}
                          <small className="muted">#{account.user_id}</small>
                        </td>
                        <td data-label="Players">
                          {account.players.map((p) => p.name).join(', ') || (
                            <span className="muted">No players yet</span>
                          )}
                        </td>
                        {!moderation && (
                          <td data-label="Role">
                            {account.role === 'player' ? (
                              'Player'
                            ) : (
                              <Badge tone="blue">
                                {account.role === 'admin' ? 'Administrator' : 'Moderator'}
                              </Badge>
                            )}
                          </td>
                        )}
                        <td data-label="Standing">
                          <span className="badge-row">
                            <Badge
                              tone={
                                account.standing?.kind === 'banned'
                                  ? 'red'
                                  : account.standing?.kind === 'restricted'
                                    ? 'amber'
                                    : account.standing
                                      ? 'green'
                                      : 'neutral'
                              }
                            >
                              {standingLabel[account.standing?.kind ?? 'key']}
                            </Badge>
                            {account.muted && <Badge tone="violet">Muted</Badge>}
                          </span>
                          {moderation && reasons(account) && (
                            <span className="block muted">{reasons(account)}</span>
                          )}
                        </td>
                        {moderation ? (
                          <td data-label="Until">{until(account)}</td>
                        ) : (
                          <td className="numeric" data-label="Balance">
                            {account.bp.toLocaleString()} BP
                          </td>
                        )}
                        <td className="row-actions">
                          {moderation ? (
                            <Button
                              aria-label={`Moderate ${name}`}
                              onClick={() => setModerationId(account.user_id)}
                            >
                              <ShieldCheck size={15} /> Moderate
                            </Button>
                          ) : (
                            <Button
                              aria-label={`Give BP to ${name}`}
                              disabled={
                                session.role !== 'admin' ||
                                Boolean(stored.intent) ||
                                Boolean(stored.error)
                              }
                              title={session.role !== 'admin' ? 'Administrators only' : undefined}
                              onClick={() => giveBp(account)}
                            >
                              <Coins size={15} /> Give BP
                            </Button>
                          )}
                        </td>
                      </tr>
                    )
                  })}
                </tbody>
              </table>
              {filtered.length === 0 && (
                <div className="connected-empty">
                  <p>
                    {moderation && standingFilter === 'sanctioned' && !query
                      ? 'Nobody is banned, restricted or muted.'
                      : filtering
                        ? 'No accounts match your filters.'
                        : 'No accounts yet.'}
                  </p>
                  {filtering && (
                    <Button
                      onClick={() => {
                        setQuery('')
                        setStandingFilter('all')
                      }}
                    >
                      {moderation && standingFilter === 'sanctioned' && !query
                        ? 'Show all accounts'
                        : 'Clear filters'}
                    </Button>
                  )}
                </div>
              )}
              <div className="table-footer" aria-live="polite">
                {filtered.length} of {accounts.data?.accounts.length ?? 0} accounts
              </div>
            </div>
          )}
        </Panel>
      )}
      {full && (
        <>
          <ConnectedAudit />
          <ConnectedLogs />
          <ConnectedBackups session={session} />
        </>
      )}
      {accountPage && <div className="account-action-hosts">{actionControls}</div>}
      {(!accountPage || detailId !== null) && (
        <ConnectedAccountDialog
          key={accountPage ? detailId : 'integration'}
          page={accountPage}
          grantBlocked={Boolean(stored.intent) || Boolean(stored.error)}
          onGiveBp={(account) => {
            if (!stored.intent && !stored.error) giveBp(account)
          }}
          session={session}
          userId={detailId}
          onChange={setDetailId}
          onDelete={(account) => {
            if (!accountPage) setDetailId(null)
            setDeletionId(account.user_id)
          }}
          onDeletePlayer={(account, player) =>
            setPlayerDeletion({
              user_id: account.user_id,
              player_id: player.player_id,
              name: player.name,
              online: player.online ?? false,
            })
          }
          onModerate={(account) => {
            if (!accountPage) setDetailId(null)
            setModerationId(account.user_id)
          }}
          onGift={(player) => {
            if (!accountPage) setDetailId(null)
            setGiftTarget(player)
          }}
          onRevealKey={(account) => {
            if (!accountPage) setDetailId(null)
            setKeyAction({ kind: 'reveal', user_id: account.user_id })
          }}
          onResetPassword={(account) => {
            if (!accountPage) setDetailId(null)
            setCredentialAction({
              kind: 'reset_password',
              user_id: account.user_id,
              login: account.login ?? `Account #${account.user_id}`,
            })
          }}
        />
      )}
      {full && (
        <>
          <ConnectedInvites session={session} />
          <ConnectedCodes session={session} />
          <ConnectedSettings session={session} />
        </>
      )}
      <Modal
        open={open}
        onOpenChange={(value) => {
          if (!grant.isPending) setOpen(value)
        }}
        title="Give BP"
        description={`Account #${stored.intent?.data.user_id ?? selected?.user_id ?? ''}. The player is told by D-Mail.`}
      >
        <form id="connected-grant" onSubmit={submit} className="modal-body">
          <Field id="connected-bp" label="BP amount">
            <Input
              id="connected-bp"
              type="number"
              min={1}
              max={4294967295}
              step={1}
              required
              value={stored.intent?.data.amount ?? amount}
              disabled={Boolean(stored.intent) || grant.isPending}
              onChange={(e) => setAmount(e.target.value)}
            />
          </Field>
          {grant.error && (
            <p className="connected-error" role="alert">
              {stored.intent ? 'We could not confirm this grant.' : 'The grant was refused.'}{' '}
              {errorText(grant.error)}
              {stored.intent && ' Retry this same request to avoid adding BP twice.'}
            </p>
          )}
          {stored.intent && (
            <p className="field-hint">Request ID: {stored.intent.headers['Idempotency-Key']}</p>
          )}
        </form>
        <div className="modal-actions">
          {stored.intent && <span className="muted">Request saved for safe retry</span>}
          <div className="action-group">
            <Button disabled={grant.isPending} onClick={() => setOpen(false)}>
              {stored.intent ? 'Close' : 'Cancel'}
            </Button>
            <Button
              variant="primary"
              type="submit"
              form="connected-grant"
              disabled={
                grant.isPending ||
                Boolean(stored.error) ||
                session.role !== 'admin' ||
                (!stored.intent && !validAmount)
              }
            >
              {grant.isPending && <LoaderCircle size={16} className="animate-spin" />}
              {grant.isPending ? 'Saving…' : stored.intent ? 'Retry same grant' : 'Add BP'}
            </Button>
          </div>
        </div>
      </Modal>
    </>
  )
}
