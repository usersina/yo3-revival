import { useEffect, useRef, useState } from 'react'
import type { FormEvent } from 'react'
import { useQueryClient } from '@tanstack/react-query'
import { Check, CircleAlert, Info, LoaderCircle, RefreshCw, X } from 'lucide-react'
import { Badge, Button, Field, Modal, Panel, ReadOnlyNote } from './components/ui'
import { Input, SelectControl, SelectOption } from './components/form-controls'
import {
  getGetProviderQueryKey,
  getListSettingsQueryKey,
  useChangeProvider,
  useChangeSettings,
  useGetProvider,
  useListNpcs,
  useListProviderModels,
  useListSettings,
  useTestProvider,
} from './api/generated/http/client'
import type {
  ProviderRequest,
  ProviderView,
  SettingRow,
  StaffSession,
  TestResult,
} from './api/generated/http/models'
import { ApiHttpError } from './api/transport'
import { LIST_AFTER, PLAY, SENT, addressOk, chosenLine, failedStep } from './npc-minds'

const errorText = (error: unknown) =>
  error instanceof ApiHttpError
    ? error.message
    : 'Could not reach the server. Check the connection and retry.'

type Tested =
  | { kind: 'idle' }
  | { kind: 'running' }
  | { kind: 'done'; result: TestResult }
  | { kind: 'failed'; why: string }

type Listing =
  | { state: 'nothing' }
  | { state: 'looking' }
  | { state: 'listed'; models: string[] }
  | { state: 'unlisted'; why: string }

function ProviderDialog({
  provider,
  onClose,
  onSaved,
}: {
  provider: ProviderView
  onClose: () => void
  onSaved: (message: string) => void
}) {
  const [url, setUrl] = useState(provider.configured ? provider.url : '')
  const [key, setKey] = useState('')
  const [replacing, setReplacing] = useState(false)
  const [removingKey, setRemovingKey] = useState(false)
  const [model, setModel] = useState(provider.configured ? provider.model : '')
  const [listing, setListing] = useState<Listing>({ state: 'nothing' })
  const [tested, setTested] = useState<Tested>({ kind: 'idle' })
  const [confirmRemove, setConfirmRemove] = useState(false)
  const check = useRef(0)
  const attempt = useRef<{ signature: string; id: string } | null>(null)
  const listModels = useListProviderModels()
  const test = useTestProvider()
  const change = useChangeProvider()
  const savedKey = provider.token_saved || provider.token_unreadable
  const typedKey = removingKey ? '' : key.trim()
  const modelName = model.trim() || provider.default_model
  const typed = url.trim() !== ''
  const ready = addressOk(url) && modelName !== ''
  const busy = change.isPending

  // The address is asked for its models once typing pauses; only the latest answer counts. A saved address with no new
  // key lists with its saved key, on the server.
  const { mutate: ask } = listModels
  useEffect(() => {
    const mine = ++check.current
    if (!addressOk(url)) return
    const timer = setTimeout(() => {
      setListing({ state: 'looking' })
      ask(
        {
          data: { url: url.trim(), token: typedKey || null },
          headers: { 'Idempotency-Key': crypto.randomUUID() },
        },
        {
          onSuccess: (list) => {
            if (mine !== check.current) return
            if (list.listed && list.models.length > 0) {
              setListing({ state: 'listed', models: list.models })
              setModel((m) => (m.trim() ? m : list.models[0]))
            } else
              setListing({
                state: 'unlisted',
                why: 'It lists no models: type the model’s name.',
              })
          },
          onError: (error) => {
            if (mine !== check.current) return
            // The server explains a provider's refusal in its first line (the provider's own words follow it).
            const said =
              error instanceof ApiHttpError && error.status === 400
                ? error.message.split('\n')[0].trim()
                : ''
            setListing({
              state: 'unlisted',
              why: said || 'No answer from there yet: check the address.',
            })
          },
        },
      )
    }, LIST_AFTER)
    return () => clearTimeout(timer)
  }, [url, typedKey, ask])

  function edited() {
    setTested({ kind: 'idle' })
  }
  function runTest() {
    setTested({ kind: 'running' })
    test.mutate(
      {
        data: { url: url.trim(), model: modelName, token: typedKey || null },
        headers: { 'Idempotency-Key': crypto.randomUUID() },
      },
      {
        onSuccess: (result) => setTested({ kind: 'done', result }),
        onError: () =>
          setTested({ kind: 'failed', why: 'That address can’t be tested: check it.' }),
      },
    )
  }
  function save(event: FormEvent) {
    event.preventDefault()
    if (!ready || busy) return
    // An unconfirmed save retried with the same input keeps its ID; changed input gets a new one.
    const data: ProviderRequest = {
      kind: 'set',
      url: url.trim(),
      model: modelName,
      ...(removingKey ? { token: '' } : typedKey ? { token: typedKey } : {}),
    }
    const signature = JSON.stringify(data)
    if (attempt.current?.signature !== signature)
      attempt.current = { signature, id: crypto.randomUUID() }
    change.mutate(
      { data, headers: { 'Idempotency-Key': attempt.current.id } },
      { onSuccess: (result) => onSaved(result.message) },
    )
  }
  function remove() {
    change.mutate(
      { data: { kind: 'clear' }, headers: { 'Idempotency-Key': crypto.randomUUID() } },
      { onSuccess: (result) => onSaved(result.message) },
    )
  }

  const step = (ok: boolean, failed: boolean, text: string) => (
    <li className={ok ? 'step-met' : failed ? 'step-broken' : 'step-pending'}>
      {ok ? <Check size={15} /> : failed ? <X size={15} /> : <CircleAlert size={15} />}
      {text}
    </li>
  )
  const report = tested.kind === 'done' ? tested.result : null

  let addressLine: string | null = null
  if (typed && !addressOk(url)) addressLine = 'It starts with http:// or https://.'
  else if (listing.state === 'looking') addressLine = 'Asking for its models…'
  else if (listing.state === 'listed')
    addressLine = listing.models.length === 1 ? '1 model' : `${listing.models.length} models`
  else if (listing.state === 'unlisted') addressLine = listing.why

  const options =
    listing.state === 'listed'
      ? model.trim() && !listing.models.includes(model)
        ? [model, ...listing.models]
        : listing.models
      : []

  return (
    <Modal
      open
      onOpenChange={(value) => {
        if (!value && !busy) onClose()
      }}
      title="Language model"
      description={SENT}
    >
      <form id="provider-form" onSubmit={save} className="modal-body">
        <Field
          id="provider-url"
          label="Address"
          hint="An OpenAI-compatible base URL, for example http://localhost:11434/v1 for Ollama."
        >
          <Input
            id="provider-url"
            value={url}
            placeholder="http://localhost:11434/v1"
            autoComplete="off"
            spellCheck={false}
            disabled={busy}
            onChange={(e) => {
              setUrl(e.target.value)
              setListing({ state: 'nothing' })
              edited()
            }}
          />
        </Field>
        {addressLine && (
          <p
            role="status"
            className={`provider-line${typed && !addressOk(url) ? ' provider-line-broken' : ''}`}
            data-testid="address-line"
          >
            {addressLine}
          </p>
        )}
        {savedKey && !replacing && !removingKey ? (
          <div className="provider-key" data-testid="saved-key">
            <span className="field-label-text">API key</span>
            <strong>
              {provider.token_unreadable ? 'Saved, but it can’t be read: replace it.' : 'Saved'}
            </strong>
            <div className="action-group">
              <Button
                disabled={busy}
                onClick={() => {
                  setReplacing(true)
                  edited()
                }}
              >
                Replace
              </Button>
              <Button
                variant="danger"
                disabled={busy}
                onClick={() => {
                  setRemovingKey(true)
                  edited()
                }}
              >
                Remove key
              </Button>
            </div>
          </div>
        ) : removingKey ? (
          <div className="provider-key" data-testid="removing-key">
            <span className="field-label-text">API key</span>
            <strong>Removed at Save</strong>
            <Button
              onClick={() => {
                setRemovingKey(false)
                edited()
              }}
            >
              Keep it
            </Button>
          </div>
        ) : (
          <Field
            id="provider-key"
            label="API key"
            hint="Only if the service needs one. It is kept on the server and never shown again."
          >
            <Input
              id="provider-key"
              type="password"
              value={key}
              autoComplete="new-password"
              disabled={busy}
              onChange={(e) => {
                setKey(e.target.value)
                edited()
              }}
            />
            {replacing && (
              <Button
                disabled={busy}
                onClick={() => {
                  setReplacing(false)
                  setKey('')
                  edited()
                }}
              >
                Keep the saved one
              </Button>
            )}
          </Field>
        )}
        <Field id="provider-model" label="Model">
          {listing.state === 'listed' ? (
            <SelectControl
              id="provider-model"
              value={model}
              disabled={busy}
              onValueChange={(value) => {
                setModel(value)
                edited()
              }}
            >
              {options.map((name) => (
                <SelectOption key={name} value={name}>
                  {name}
                </SelectOption>
              ))}
            </SelectControl>
          ) : (
            <Input
              id="provider-model"
              value={model}
              placeholder={provider.default_model}
              autoComplete="off"
              spellCheck={false}
              disabled={busy}
              onChange={(e) => {
                setModel(e.target.value)
                edited()
              }}
            />
          )}
        </Field>
        <div className="provider-test">
          <Button disabled={!ready || busy || tested.kind === 'running'} onClick={runTest}>
            {tested.kind === 'running' && <LoaderCircle size={16} className="animate-spin" />}
            Test
          </Button>
          <div aria-live="polite" data-testid="test-result">
            {tested.kind === 'idle' && <p className="muted">Checks it answers before you save.</p>}
            {tested.kind === 'running' && (
              <p className="muted">Testing… a model on this PC may take a while to load.</p>
            )}
            {tested.kind === 'failed' && (
              <p className="provider-line provider-line-broken">{tested.why}</p>
            )}
            {report && (
              <>
                <ul className="provider-steps" aria-label="Test result">
                  {step(report.reachable, report.failed === 'unreachable', 'It’s reachable')}
                  {step(report.token_accepted, report.failed === 'token', 'It takes the key')}
                  {step(
                    report.model_answered,
                    report.failed === 'model',
                    report.model_answered && report.ms != null
                      ? `The model answers (${(Math.max(report.ms, 100) / 1000).toFixed(1)} s)`
                      : 'The model answers',
                  )}
                </ul>
                {report.failed && <p className="muted">{failedStep(report.failed)}</p>}
              </>
            )}
          </div>
        </div>
        {change.error && (
          <div role="alert" className="connected-error">
            <p>{errorText(change.error)}</p>
          </div>
        )}
      </form>
      <div className="modal-actions">
        {confirmRemove ? (
          <>
            <span>
              <strong>Remove it and its key?</strong>
            </span>
            <div className="action-group">
              <Button disabled={busy} onClick={() => setConfirmRemove(false)}>
                Cancel
              </Button>
              <Button variant="danger" disabled={busy} onClick={remove}>
                {busy && <LoaderCircle size={16} className="animate-spin" />}
                Remove
              </Button>
            </div>
          </>
        ) : (
          <>
            {provider.configured ? (
              <Button variant="danger" disabled={busy} onClick={() => setConfirmRemove(true)}>
                Remove…
              </Button>
            ) : (
              <span className="muted">Admins only</span>
            )}
            <div className="action-group">
              <Button disabled={busy} onClick={onClose}>
                Cancel
              </Button>
              <Button
                variant="primary"
                type="submit"
                form="provider-form"
                disabled={!ready || busy}
              >
                {busy && <LoaderCircle size={16} className="animate-spin" />}
                Save
              </Button>
            </div>
          </>
        )}
      </div>
    </Modal>
  )
}

const find = (rows: SettingRow[] | undefined, name: string) => rows?.find((r) => r.name === name)
const numberRange = (row: SettingRow | undefined) =>
  row?.input.kind === 'number' ? { min: row.input.min, max: row.input.max } : { min: 0, max: 0 }

const limitFields = [
  { name: 'npc-llm-seconds', label: 'One move', unit: 'seconds' },
  { name: 'npc-llm-turn-seconds', label: 'One turn', unit: 'seconds' },
  { name: 'npc-llm-calls', label: 'Answers in a duel', unit: 'answers' },
  { name: 'npc-llm-blend', label: 'The model’s weight', unit: '' },
] as const

type Saver = (changes: [string, string][]) => Promise<void>

function NpcPicker({
  current,
  names,
  save,
  saving,
  error,
  onClose,
}: {
  current: string
  names: string[]
  save: Saver
  saving: boolean
  error: unknown
  onClose: () => void
}) {
  const chosen = current
    .split(',')
    .map((n) => n.trim())
    .filter(Boolean)
  const [every, setEvery] = useState(
    chosen.length === 0 || chosen.some((n) => n.toLowerCase() === 'all'),
  )
  // Names the setting lists that no NPC has are kept, ticked.
  const all = [
    ...names,
    ...chosen.filter(
      (n) => n.toLowerCase() !== 'all' && !names.some((m) => m.toLowerCase() === n.toLowerCase()),
    ),
  ]
  const [ticked, setTicked] = useState<string[]>(() =>
    every ? [] : all.filter((n) => chosen.some((c) => c.toLowerCase() === n.toLowerCase())),
  )
  // The NPCs in the list's order, whichever was ticked first.
  const value = every ? 'all' : all.filter((n) => ticked.includes(n)).join(', ')
  const flip = (name: string, on: boolean) => {
    // Under Every NPC every box shows ticked: unticking one leaves every NPC but that one.
    const base = every ? all : ticked
    setEvery(false)
    setTicked(on ? [...base.filter((n) => n !== name), name] : base.filter((n) => n !== name))
  }
  const count = every ? all.length : ticked.length
  return (
    <Modal
      open
      onOpenChange={(open) => {
        if (!open && !saving) onClose()
      }}
      title="Which NPCs"
      description="The NPCs the model plays and talks for; the others stay as they are. From the next duel."
      wide
    >
      <form
        id="npcs-form"
        className="modal-body"
        onSubmit={(e) => {
          e.preventDefault()
          if (value && !saving) void save([['npc-llm-npcs', value]]).then(onClose, () => undefined)
        }}
      >
        <label className="profile-role-confirm">
          <input
            type="checkbox"
            checked={every}
            disabled={saving}
            onChange={(e) => {
              setEvery(e.target.checked)
              if (e.target.checked) setTicked([])
            }}
          />
          Every NPC, those an update adds too
        </label>
        <ul className="npc-grid" aria-label="NPCs">
          {all.map((name) => (
            <li key={name}>
              <label>
                <input
                  type="checkbox"
                  checked={every || ticked.includes(name)}
                  disabled={saving}
                  onChange={(e) => flip(name, e.target.checked)}
                />
                {name}
              </label>
            </li>
          ))}
        </ul>
        <p className={`provider-line${value ? '' : ' provider-line-broken'}`} role="status">
          {every
            ? 'Every NPC'
            : count === 0
              ? 'Tick at least one NPC, or every NPC.'
              : count === 1
                ? '1 NPC'
                : `${count} NPCs`}
        </p>
        {Boolean(error) && (
          <div role="alert" className="connected-error">
            <p>{errorText(error)}</p>
          </div>
        )}
      </form>
      <div className="modal-actions">
        <span className="muted">Admins only</span>
        <div className="action-group">
          <Button disabled={saving} onClick={onClose}>
            Cancel
          </Button>
          <Button variant="primary" type="submit" form="npcs-form" disabled={!value || saving}>
            {saving && <LoaderCircle size={16} className="animate-spin" />}
            Save
          </Button>
        </div>
      </div>
    </Modal>
  )
}

function LimitsDialog({
  rows,
  save,
  saving,
  error,
  onClose,
}: {
  rows: SettingRow[]
  save: Saver
  saving: boolean
  error: unknown
  onClose: () => void
}) {
  const [values, setValues] = useState<Record<string, string>>(() =>
    Object.fromEntries(limitFields.map((f) => [f.name, find(rows, f.name)?.value ?? ''])),
  )
  const valid = (name: string) => {
    const { min, max } = numberRange(find(rows, name))
    return (
      /^\d{1,6}$/.test(values[name]) && Number(values[name]) >= min && Number(values[name]) <= max
    )
  }
  const allValid = limitFields.every((f) => valid(f.name))
  function submit(event: FormEvent) {
    event.preventDefault()
    if (!allValid || saving) return
    // Only the values that changed, each one audited.
    const changes = limitFields
      .filter((f) => Number(values[f.name]) !== Number(find(rows, f.name)?.value))
      .map((f): [string, string] => [f.name, String(Number(values[f.name]))])
    if (changes.length === 0) onClose()
    else void save(changes).then(onClose, () => undefined)
  }
  return (
    <Modal
      open
      onOpenChange={(open) => {
        if (!open && !saving) onClose()
      }}
      title="Limits"
      description="Past these, the duel bot and the NPCs’ usual lines answer instead."
    >
      <form id="limits-form" className="modal-body" onSubmit={submit}>
        {limitFields.map((f) => {
          const { min, max } = numberRange(find(rows, f.name))
          return (
            <Field
              key={f.name}
              id={f.name}
              label={f.label}
              hint={`${min} to ${max}${f.unit ? ` ${f.unit}` : ''}${
                f.name === 'npc-llm-blend'
                  ? '. 100 plays the model’s pick, 0 the bot’s; between, how sure the model is decides.'
                  : ''
              }`}
            >
              <Input
                id={f.name}
                type="number"
                inputMode="numeric"
                min={min}
                max={max}
                step={1}
                required
                value={values[f.name]}
                disabled={saving}
                onChange={(e) => setValues({ ...values, [f.name]: e.target.value })}
              />
            </Field>
          )
        })}
        {Boolean(error) && (
          <div role="alert" className="connected-error">
            <p>{errorText(error)}</p>
          </div>
        )}
      </form>
      <div className="modal-actions">
        <span className="muted">Admins only</span>
        <div className="action-group">
          <Button disabled={saving} onClick={onClose}>
            Cancel
          </Button>
          <Button variant="primary" type="submit" form="limits-form" disabled={!allValid || saving}>
            {saving && <LoaderCircle size={16} className="animate-spin" />}
            Save
          </Button>
        </div>
      </div>
    </Modal>
  )
}

export function ConnectedNpcs({ session }: { session: StaffSession }) {
  const client = useQueryClient()
  const admin = session.role === 'admin'
  const provider = useGetProvider({ query: { enabled: admin } })
  const settings = useListSettings({
    query: { enabled: admin && provider.data?.configured === true },
  })
  const npcs = useListNpcs({ query: { enabled: admin } })
  const [dialog, setDialog] = useState<'model' | 'npcs' | 'limits' | null>(null)
  const [notice, setNotice] = useState('')
  const [failure, setFailure] = useState<unknown>(null)
  const change = useChangeSettings()
  const rows = settings.data?.settings
  const configured = provider.data?.configured === true
  const busy = change.isPending

  const save: Saver = async (changes) => {
    setFailure(null)
    setNotice('')
    try {
      for (const [name, value] of changes)
        await change.mutateAsync({
          data: { kind: 'set', name, value },
          headers: { 'Idempotency-Key': crypto.randomUUID() },
        })
      setNotice('Saved: from the next duel.')
    } catch (error) {
      setFailure(error)
      throw error
    } finally {
      void client.invalidateQueries({ queryKey: getListSettingsQueryKey() })
    }
  }
  const quick = (name: string, value: string) => void save([[name, value]]).catch(() => undefined)

  if (!admin)
    return (
      <section aria-label="NPC language model" className="connected-npcs">
        <Panel title="Language model" description={SENT}>
          <ReadOnlyNote>Only administrators set up the language model.</ReadOnlyNote>
        </Panel>
      </section>
    )

  const p = provider.data
  const play = find(rows, 'npc-llm-play')
  const chat = find(rows, 'npc-llm-chat')
  const which = find(rows, 'npc-llm-npcs')
  const soon = ' The duel bot plays a move whenever the model is slow or fails.'
  return (
    <section aria-label="NPC language model" className="connected-npcs">
      {notice && (
        <p className="inline-notice notice-success" role="status">
          {notice}
        </p>
      )}
      <Panel
        title="Language model"
        description="An AI model NPCs can play and talk with: one running on the server’s machine (Ollama, LM Studio) or an online service that works like OpenAI’s. The duel bot and the NPCs’ usual lines take over whenever it is slow or fails."
        action={
          <div className="action-group">
            <Button
              aria-label="Refresh language model"
              onClick={() => void provider.refetch()}
              disabled={provider.isFetching}
            >
              <RefreshCw size={16} className={provider.isFetching ? 'spin' : undefined} />
            </Button>
            <Button
              variant="primary"
              disabled={!p}
              onClick={() => {
                setNotice('')
                setDialog('model')
              }}
            >
              {configured ? 'Change…' : 'Set up…'}
            </Button>
          </div>
        }
      >
        <div className="inline-notice">
          <Info size={17} />
          <span>{SENT}</span>
        </div>
        {provider.isPending && (
          <p role="status" className="connected-state">
            <LoaderCircle size={17} className="animate-spin" />
            Loading the language model…
          </p>
        )}
        {provider.error && (
          <p role="alert" className="connected-error">
            The language model could not be read. {errorText(provider.error)}
          </p>
        )}
        {p && (
          <dl className="profile-facts mfa-facts" aria-label="Language model status">
            <div>
              <dt>Status</dt>
              <dd>
                <Badge tone={configured ? 'green' : 'neutral'}>
                  {configured ? 'Set up' : 'None: NPCs play and speak as before'}
                </Badge>
              </dd>
            </div>
            {configured && (
              <>
                <div>
                  <dt>Address</dt>
                  <dd>
                    <code>{p.url}</code>
                  </dd>
                </div>
                <div>
                  <dt>Model</dt>
                  <dd>
                    <code>{p.model}</code>
                  </dd>
                </div>
                <div>
                  <dt>API key</dt>
                  <dd>
                    {p.token_unreadable ? (
                      <Badge tone="amber">Needs to be entered again</Badge>
                    ) : p.token_saved ? (
                      <Badge tone="green">Saved</Badge>
                    ) : (
                      <Badge>None</Badge>
                    )}
                  </dd>
                </div>
                <div>
                  <dt>JSON</dt>
                  <dd>{p.json_mode ? p.json_mode.replace('_', ' ') : 'Not tested yet'}</dd>
                </div>
              </>
            )}
          </dl>
        )}
      </Panel>

      {configured && (
        <Panel
          title="How NPCs use it"
          description={`These apply from the next duel.${soon}`}
          className="npc-settings"
        >
          {settings.isPending && (
            <p role="status" className="connected-state">
              <LoaderCircle size={17} className="animate-spin" />
              Loading settings…
            </p>
          )}
          {settings.error && (
            <p role="alert" className="connected-error">
              The settings could not be read. {errorText(settings.error)}
            </p>
          )}
          {Boolean(failure) && dialog === null && (
            <p role="alert" className="connected-error">
              {errorText(failure)}
            </p>
          )}
          {rows && play && chat && which && (
            <>
              <div className="setting-row" data-testid="setting-npc-llm-play">
                <div>
                  <strong>How NPCs play</strong>
                  <p>
                    Guided by the model, it picks among the moves the duel bot rates best; with the
                    model’s own choice, among every legal move; playing as the character, it decides
                    from the cards’ texts, its deck and the duel so far, with no word from the bot.
                    The duel bot plays a move whenever the model is slow or fails.
                  </p>
                </div>
                <Field id="npc-llm-play" label="How NPCs play">
                  <SelectControl
                    id="npc-llm-play"
                    value={play.value}
                    disabled={busy}
                    onValueChange={(value) => quick('npc-llm-play', value)}
                  >
                    {(play.input.kind === 'choice' ? play.input.choices : []).map((c) => (
                      <SelectOption key={c} value={c}>
                        {PLAY[c] ?? c}
                      </SelectOption>
                    ))}
                  </SelectControl>
                </Field>
              </div>
              <div className="setting-row" data-testid="setting-npc-llm-chat">
                <div>
                  <strong>NPCs talk with it</strong>
                  <p>
                    NPCs speak in the duel’s chat in their own words and in character, and with
                    their usual lines when the model is slow or fails. Players see a note from
                    Server in the duel’s chat naming the NPC and the model’s host.
                  </p>
                </div>
                <label className="profile-role-confirm">
                  <input
                    type="checkbox"
                    checked={chat.value === 'on'}
                    disabled={busy}
                    onChange={(e) => quick('npc-llm-chat', e.target.checked ? 'on' : 'off')}
                  />
                  NPCs talk with the model
                </label>
              </div>
              <div className="setting-row" data-testid="setting-npc-llm-npcs">
                <div>
                  <strong>Which NPCs</strong>
                  <p>The NPCs the model plays and talks for; the others stay as they are.</p>
                </div>
                <div className="setting-value">
                  <span data-testid="chosen-npcs">{chosenLine(which.value)}</span>
                  <Button
                    disabled={busy || !npcs.data}
                    onClick={() => {
                      setFailure(null)
                      setNotice('')
                      setDialog('npcs')
                    }}
                  >
                    Choose…
                  </Button>
                </div>
              </div>
              <div className="setting-row" data-testid="setting-npc-llm-limits">
                <div>
                  <strong>Limits</strong>
                  <p>
                    How long the model may think about one move and one turn, how many answers one
                    duel may ask for, and how much its choice counts against the duel bot’s.
                  </p>
                </div>
                <div className="setting-value">
                  <span data-testid="limits-line">
                    {find(rows, 'npc-llm-seconds')?.value} s a move,{' '}
                    {find(rows, 'npc-llm-turn-seconds')?.value} s a turn,{' '}
                    {find(rows, 'npc-llm-calls')?.value} answers a duel.
                  </span>
                  <Button
                    disabled={busy}
                    onClick={() => {
                      setFailure(null)
                      setNotice('')
                      setDialog('limits')
                    }}
                  >
                    Change…
                  </Button>
                </div>
              </div>
            </>
          )}
        </Panel>
      )}

      {dialog === 'model' && p && (
        <ProviderDialog
          provider={p}
          onClose={() => setDialog(null)}
          onSaved={(message) => {
            setNotice(message)
            setDialog(null)
            void client.invalidateQueries({ queryKey: getGetProviderQueryKey() })
            void client.invalidateQueries({ queryKey: getListSettingsQueryKey() })
          }}
        />
      )}
      {dialog === 'npcs' && which && npcs.data && (
        <NpcPicker
          current={which.value}
          names={npcs.data.names}
          save={save}
          saving={busy}
          error={failure}
          onClose={() => setDialog(null)}
        />
      )}
      {dialog === 'limits' && rows && (
        <LimitsDialog
          rows={rows}
          save={save}
          saving={busy}
          error={failure}
          onClose={() => setDialog(null)}
        />
      )}
    </section>
  )
}
