import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { vi, expect, test, afterEach } from 'vitest'
import { ConnectedNpcs } from './ConnectedNpcs'
import { addressOk, chosenLine, failedStep } from './npc-minds'
import type { StaffSession } from './api/generated/http/models'

afterEach(() => vi.unstubAllGlobals())

const json = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } })

const view = (over: object = {}) => ({
  configured: false,
  url: '',
  model: '',
  token_saved: false,
  token_unreadable: false,
  json_mode: null,
  default_model: 'qwen3',
  message: '',
  ...over,
})
const saved = view({
  configured: true,
  url: 'http://localhost:11434/v1',
  model: 'qwen3:8b',
  token_saved: true,
})
const setting = (name: string, value: string, input: object) => ({
  name,
  value,
  default_value: value,
  help: '',
  applies: 'from the next duel',
  overridden: false,
  input,
})
const settings = () => ({
  checked_at: new Date().toISOString(),
  settings: [
    setting('npc-llm-play', 'off', { kind: 'choice', choices: ['off', 'guided', 'free', 'own'] }),
    setting('npc-llm-chat', 'off', { kind: 'choice', choices: ['off', 'on'] }),
    setting('npc-llm-npcs', 'all', { kind: 'text', max_length: 1000 }),
    setting('npc-llm-seconds', '20', { kind: 'number', min: 1, max: 300 }),
    setting('npc-llm-turn-seconds', '90', { kind: 'number', min: 1, max: 3600 }),
    setting('npc-llm-calls', '200', { kind: 'number', min: 1, max: 100000 }),
    setting('npc-llm-blend', '100', { kind: 'number', min: 0, max: 100 }),
  ],
})
const session = (role: 'admin' | 'moderator') => ({ role }) as unknown as StaffSession

type Call = { url: string; method: string; body: unknown; key: string | null }
function server(provider: object, answers: Record<string, () => Response> = {}) {
  const calls: Call[] = []
  const fetcher = vi.fn(async (url: string, init?: RequestInit) => {
    const path = new URL(url, 'http://x').pathname
    const method = init?.method ?? 'GET'
    calls.push({
      url: path,
      method,
      body: init?.body ? JSON.parse(String(init.body)) : null,
      key: new Headers(init?.headers).get('Idempotency-Key'),
    })
    const custom = answers[`${method} ${path}`]
    if (custom) return custom()
    if (path.endsWith('/provider') && method === 'GET') return json(provider)
    if (path.endsWith('/settings') && method === 'GET') return json(settings())
    if (path.endsWith('/npcs')) return json({ names: ['Seto Kaiba', 'Dartz', 'Mai Valentine'] })
    if (path.endsWith('/provider/models'))
      return json({
        models: ['qwen3:8b', 'llama3.2'],
        listed: true,
        default_model: 'qwen3',
        message: '',
      })
    if (path.endsWith('/settings') && method === 'POST')
      return json({ message: 'ok', request_id: 'x', settings: settings() })
    return json({ code: 'not_found', message: 'no' }, 404)
  })
  vi.stubGlobal('fetch', fetcher)
  return calls
}
const mount = (role: 'admin' | 'moderator' = 'admin') =>
  render(
    <QueryClientProvider
      client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}
    >
      <ConnectedNpcs session={session(role)} />
    </QueryClientProvider>,
  )

test('the helpers read addresses, which NPCs and failed steps the way Desktop does', () => {
  expect(addressOk('http://localhost:11434/v1') && addressOk(' HTTPS://x ')).toBe(true)
  expect(addressOk('ftp://x') || addressOk('http://') || addressOk('localhost:11434')).toBe(false)
  expect(chosenLine('all')).toBe('Every NPC.')
  expect(chosenLine('')).toBe('Every NPC.')
  expect(chosenLine('Dartz')).toBe('Dartz only.')
  expect(chosenLine('Dartz, Seto Kaiba, Yami Yugi, Mai Valentine')).toBe(
    'Dartz, Seto Kaiba and 2 more.',
  )
  for (const step of ['unreachable', 'token', 'model']) expect(failedStep(step)).toMatch(/[a-z]/)
})

test('a moderator is told it is admins only and nothing is asked of the server', () => {
  const calls = server(view())
  mount('moderator')
  expect(screen.getByText('Only administrators set up the language model.')).toBeVisible()
  expect(calls).toHaveLength(0)
})

test('without a provider only the form is offered: it lists models once typing stops and sends no token it was not given', async () => {
  const calls = server(view())
  mount()
  const user = userEvent.setup()
  await user.click(await screen.findByRole('button', { name: 'Set up…' }))
  expect(screen.queryByText('How NPCs use it')).toBeNull()
  const dialog = await screen.findByRole('dialog', { name: 'Language model' })
  expect(dialog).toHaveTextContent('NPCs send each duel’s state and the player’s chat')
  const save = within(dialog).getByRole('button', { name: 'Save' })
  expect(save).toBeDisabled()
  await user.type(within(dialog).getByLabelText('Address'), 'ftp://x')
  expect(within(dialog).getByTestId('address-line')).toHaveTextContent('It starts with http://')
  await user.clear(within(dialog).getByLabelText('Address'))
  await user.type(within(dialog).getByLabelText('Address'), 'http://localhost:11434/v1')
  expect(calls.some((c) => c.url.endsWith('/provider/models'))).toBe(false)
  await waitFor(
    () => expect(within(dialog).getByTestId('address-line')).toHaveTextContent('2 models'),
    {
      timeout: 3000,
    },
  )
  expect(calls.filter((c) => c.url.endsWith('/provider/models'))).toHaveLength(1)
  expect(within(dialog).getByLabelText('Model')).toHaveAttribute('data-value', 'qwen3:8b')
  await user.type(within(dialog).getByLabelText('API key'), 'sk-new')
  expect(within(dialog).getByLabelText('API key')).toHaveAttribute('type', 'password')
  await user.click(save)
  await waitFor(() =>
    expect(calls.some((c) => c.url.endsWith('/provider') && c.method === 'POST')).toBe(true),
  )
  const post = calls.find((c) => c.url.endsWith('/provider') && c.method === 'POST')!
  expect(post.body).toEqual({
    kind: 'set',
    url: 'http://localhost:11434/v1',
    model: 'qwen3:8b',
    token: 'sk-new',
  })
  expect(post.key).toMatch(/^[A-Za-z0-9_-]{16,128}$/)
})

test('a model that lists nothing is typed in a field showing the default; a saved key shows only as Saved and is kept, replaced or removed on purpose', async () => {
  const calls = server(saved, {
    'POST /panel/api/v1/provider/models': () =>
      json({ models: [], listed: false, default_model: 'qwen3', message: '' }),
    'POST /panel/api/v1/provider': () =>
      json({ request_id: 'r', message: 'Provider saved', provider: saved }),
  })
  mount()
  const user = userEvent.setup()
  expect(await screen.findByText('Saved')).toBeVisible()
  await user.click(screen.getByRole('button', { name: 'Change…' }))
  const dialog = await screen.findByRole('dialog', { name: 'Language model' })
  expect(within(dialog).getByTestId('saved-key')).toHaveTextContent('Saved')
  expect(dialog.querySelector('input[type="password"]')).toBeNull()
  await waitFor(
    () => expect(within(dialog).getByTestId('address-line')).toHaveTextContent('lists no models'),
    {
      timeout: 3000,
    },
  )
  const model = within(dialog).getByLabelText('Model')
  expect(model).toHaveValue('qwen3:8b')
  await user.clear(model)
  expect(model).toHaveAttribute('placeholder', 'qwen3')
  // Keeping the key: the request leaves the token out, so the server keeps it.
  await user.click(within(dialog).getByRole('button', { name: 'Save' }))
  await waitFor(() =>
    expect(calls.filter((c) => c.url.endsWith('/provider') && c.method === 'POST')).toHaveLength(1),
  )
  expect(calls.find((c) => c.method === 'POST' && c.url.endsWith('/provider'))!.body).toEqual({
    kind: 'set',
    url: 'http://localhost:11434/v1',
    model: 'qwen3',
  })
  // Removing the key sends an empty token.
  await user.click((await screen.findAllByRole('button', { name: 'Change…' }))[0])
  const again = await screen.findByRole('dialog', { name: 'Language model' })
  await user.click(within(again).getByRole('button', { name: 'Remove key' }))
  expect(within(again).getByTestId('removing-key')).toHaveTextContent('Removed at Save')
  await user.click(within(again).getByRole('button', { name: 'Save' }))
  await waitFor(() =>
    expect(calls.filter((c) => c.url.endsWith('/provider') && c.method === 'POST')).toHaveLength(2),
  )
  expect(
    calls.filter((c) => c.method === 'POST' && c.url.endsWith('/provider'))[1].body,
  ).toMatchObject({ token: '' })
})

test('Test names the failing step in a plain sentence and shows the time of the one that answered', async () => {
  const report = {
    reachable: true,
    token_accepted: false,
    model_answered: false,
    failed: 'token',
    message: 'x',
    recorded: false,
  }
  let answer: object = report
  const calls = server(saved, { 'POST /panel/api/v1/provider/test': () => json(answer) })
  mount()
  const user = userEvent.setup()
  await user.click(await screen.findByRole('button', { name: 'Change…' }))
  const dialog = await screen.findByRole('dialog', { name: 'Language model' })
  await user.click(within(dialog).getByRole('button', { name: 'Test' }))
  const result = within(dialog).getByTestId('test-result')
  await waitFor(() => expect(result).toHaveTextContent('It refused the key: check the API key.'))
  expect(calls.find((c) => c.url.endsWith('/provider/test'))!.body).toEqual({
    url: 'http://localhost:11434/v1',
    model: 'qwen3:8b',
    token: null,
  })
  answer = {
    reachable: true,
    token_accepted: true,
    model_answered: true,
    failed: null,
    ms: 1530,
    json_mode: 'json_object',
    message: 'ok',
    recorded: true,
  }
  await user.click(within(dialog).getByRole('button', { name: 'Test' }))
  await waitFor(() => expect(result).toHaveTextContent('The model answers (1.5 s)'))
  expect(result).not.toHaveTextContent('refused')
})

test('removing the provider asks first', async () => {
  const calls = server(saved, {
    'POST /panel/api/v1/provider': () =>
      json({ request_id: 'r', message: 'Removed', provider: view() }),
  })
  mount()
  const user = userEvent.setup()
  await user.click(await screen.findByRole('button', { name: 'Change…' }))
  const dialog = await screen.findByRole('dialog', { name: 'Language model' })
  await user.click(within(dialog).getByRole('button', { name: 'Remove…' }))
  expect(within(dialog).getByText('Remove it and its key?')).toBeVisible()
  expect(calls.some((c) => c.method === 'POST')).toBe(false)
  await user.click(within(dialog).getByRole('button', { name: 'Remove' }))
  await waitFor(() =>
    expect(calls.find((c) => c.method === 'POST' && c.url.endsWith('/provider'))!.body).toEqual({
      kind: 'clear',
    }),
  )
})

test('the settings show once a provider is set up; NPCs are picked by name and only changed limits are saved', async () => {
  const calls = server(saved)
  mount()
  const user = userEvent.setup()
  expect(await screen.findByText('How NPCs use it')).toBeVisible()
  expect(await screen.findByTestId('chosen-npcs')).toHaveTextContent('Every NPC.')
  expect(screen.getByTestId('limits-line')).toHaveTextContent(
    '20 s a move, 90 s a turn, 200 answers a duel.',
  )
  const posted = () => calls.filter((c) => c.method === 'POST' && c.url.endsWith('/settings'))
  await user.click(screen.getByLabelText('NPCs talk with the model'))
  await waitFor(() => expect(posted()).toHaveLength(1))
  expect(posted()[0].body).toEqual({ kind: 'set', name: 'npc-llm-chat', value: 'on' })

  await user.click(screen.getByRole('button', { name: 'Choose…' }))
  const picker = await screen.findByRole('dialog', { name: 'Which NPCs' })
  const save = within(picker).getByRole('button', { name: 'Save' })
  await user.click(within(picker).getByLabelText('Every NPC, those an update adds too'))
  expect(save).toBeDisabled()
  expect(picker).toHaveTextContent('Tick at least one NPC, or every NPC.')
  await user.click(within(picker).getByLabelText('Seto Kaiba'))
  await user.click(within(picker).getByLabelText('Dartz'))
  await user.click(save)
  await waitFor(() => expect(posted()).toHaveLength(2))
  expect(posted()[1].body).toEqual({
    kind: 'set',
    name: 'npc-llm-npcs',
    value: 'Seto Kaiba, Dartz',
  })

  await user.click(
    within(screen.getByTestId('setting-npc-llm-limits')).getByRole('button', { name: 'Change…' }),
  )
  const limits = await screen.findByRole('dialog', { name: 'Limits' })
  const blend = within(limits).getByLabelText('The model’s weight')
  await user.clear(blend)
  await user.type(blend, '101')
  expect(within(limits).getByRole('button', { name: 'Save' })).toBeDisabled()
  await user.clear(blend)
  await user.type(blend, '70')
  await user.click(within(limits).getByRole('button', { name: 'Save' }))
  await waitFor(() => expect(posted()).toHaveLength(3))
  expect(posted()[2].body).toEqual({ kind: 'set', name: 'npc-llm-blend', value: '70' })
  expect(posted().map((c) => c.key)).toEqual(
    expect.arrayContaining([expect.stringMatching(/^[A-Za-z0-9_-]{16,}$/)]),
  )
})
