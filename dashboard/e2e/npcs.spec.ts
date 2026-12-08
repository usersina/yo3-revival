import { createServer } from 'node:http'
import type { Server } from 'node:http'
import type { AddressInfo } from 'node:net'
import { expect, test } from '@playwright/test'
import type { Page } from '@playwright/test'
import AxeBuilder from '@axe-core/playwright'
import {
  ModelList,
  ProviderResult,
  ProviderView,
  SettingsList,
  TestResult,
} from '../src/api/generated/validation/schemas'

const TOKEN = 'sk-e2e-secret'

/** A fake OpenAI-compatible provider that takes only TOKEN. */
let fake: Server
let base = ''
test.beforeAll(async () => {
  fake = createServer((req, res) => {
    const ok = req.headers.authorization === `Bearer ${TOKEN}`
    const send = (status: number, body: unknown) => {
      res.writeHead(status, { 'Content-Type': 'application/json' })
      res.end(JSON.stringify(body))
    }
    if (!ok) return send(401, { error: { message: 'Incorrect API key provided' } })
    if (req.url === '/v1/models')
      return send(200, { data: [{ id: 'qwen3:8b' }, { id: 'llama3.2' }] })
    req.resume()
    req.on('end', () =>
      send(200, { choices: [{ message: { role: 'assistant', content: '{"ok": true}' } }] }),
    )
  })
  await new Promise<void>((done) => fake.listen(0, '127.0.0.1', done))
  base = `http://127.0.0.1:${(fake.address() as AddressInfo).port}/v1`
})
test.afterAll(() => new Promise((done) => fake.close(done)))

async function signIn(page: Page, user = 'TestAdmin', start = '/npcs') {
  await page.goto(start)
  await page.getByLabel('User ID', { exact: true }).fill(user)
  await page.getByLabel('Password', { exact: true }).fill('DashboardDemo123!')
  const response = page.waitForResponse((r) => r.url().endsWith('/panel/api/v1/sign-in'))
  await page.getByRole('button', { name: 'Sign in', exact: true }).click()
  expect((await response).status()).toBe(200)
}
const axe = async (page: Page) =>
  (await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze()).violations

test.describe.serial('The NPC language model', () => {
  test('an admin sets the provider up, tests it and the token never comes back', async ({
    page,
  }) => {
    const bodies: string[] = []
    page.on('response', async (r) => {
      if (r.url().includes('/panel/api/')) bodies.push(await r.text().catch(() => ''))
    })
    await signIn(page)
    await expect(page.getByRole('heading', { name: 'NPC language model', level: 1 })).toBeVisible()
    await expect(page.getByText('None: NPCs play and speak as before')).toBeVisible()
    await expect(page.getByRole('heading', { name: 'How NPCs use it' })).toHaveCount(0)
    await expect(
      page.getByText(/send each duel’s state and the player’s chat/).first(),
    ).toBeVisible()
    expect(await axe(page)).toEqual([])

    await page.getByRole('button', { name: 'Set up…', exact: true }).click()
    const dialog = page.getByRole('dialog', { name: 'Language model', exact: true })
    await expect(dialog.getByRole('button', { name: 'Save', exact: true })).toBeDisabled()
    await dialog.getByLabel('Address', { exact: true }).fill('ftp://nowhere')
    await expect(dialog.getByTestId('address-line')).toHaveText(
      'It starts with http:// or https://.',
    )
    // A wrong key: the list fails in one plain sentence and the test names the failing step.
    await dialog.getByLabel('API key', { exact: true }).fill('wrong-key')
    const listed = page.waitForResponse((r) => r.url().endsWith('/panel/api/v1/provider/models'))
    await dialog.getByLabel('Address', { exact: true }).fill(base)
    expect((await listed).status()).toBe(400)
    await expect(dialog.getByTestId('address-line')).toHaveText(
      'The service refused the API key: check it, or make a new one on its keys page.',
    )
    await expect(dialog.getByLabel('Model', { exact: true })).toHaveAttribute(
      'placeholder',
      'qwen3',
    )
    const refused = page.waitForResponse((r) => r.url().endsWith('/panel/api/v1/provider/test'))
    await dialog.getByRole('button', { name: 'Test', exact: true }).click()
    expect(TestResult.parse(await (await refused).json()).failed).toBe('token')
    await expect(dialog.getByTestId('test-result')).toContainText(
      'It refused the key: check the API key.',
    )

    // The right key: the models are listed in a dropdown and the test passes with its time.
    const relisted = page.waitForResponse(
      (r) => r.url().endsWith('/panel/api/v1/provider/models') && r.status() === 200,
    )
    await dialog.getByLabel('API key', { exact: true }).fill(TOKEN)
    expect(ModelList.parse(await (await relisted).json()).models).toEqual(['llama3.2', 'qwen3:8b'])
    await expect(dialog.getByTestId('address-line')).toHaveText('2 models')
    await expect(dialog.getByLabel('Model', { exact: true })).toHaveText('llama3.2')
    await dialog.getByLabel('Model', { exact: true }).click()
    await page.getByRole('option', { name: 'qwen3:8b', exact: true }).click()
    const passed = page.waitForResponse((r) => r.url().endsWith('/panel/api/v1/provider/test'))
    await dialog.getByRole('button', { name: 'Test', exact: true }).click()
    const report = TestResult.parse(await (await passed).json())
    expect([report.failed ?? null, report.model_answered, report.recorded]).toEqual([
      null,
      true,
      false,
    ])
    await expect(dialog.getByTestId('test-result')).toContainText(/The model answers \(\d+\.\d s\)/)
    expect(await axe(page)).toEqual([])

    const saved = page.waitForResponse(
      (r) => r.url().endsWith('/panel/api/v1/provider') && r.request().method() === 'POST',
    )
    await dialog.getByRole('button', { name: 'Save', exact: true }).click()
    const result = ProviderResult.parse(await (await saved).json())
    expect(result.provider).toMatchObject({
      configured: true,
      model: 'qwen3:8b',
      token_saved: true,
    })
    await expect(dialog).not.toBeVisible()
    await expect(page.getByRole('status').filter({ hasText: 'Provider saved' })).toBeVisible()
    await expect(page.getByLabel('Language model status')).toContainText('qwen3:8b')
    await expect(page.getByLabel('Language model status')).toContainText('Saved')
    await expect(page.getByRole('heading', { name: 'How NPCs use it' })).toBeVisible()

    // The saved key shows only as Saved, and the saved provider tests itself with it.
    await page.getByRole('button', { name: 'Change…', exact: true }).first().click()
    const again = page.getByRole('dialog', { name: 'Language model', exact: true })
    await expect(again.getByTestId('saved-key')).toContainText('Saved')
    await expect(again.locator('input[type="password"]')).toHaveCount(0)
    const self = page.waitForResponse((r) => r.url().endsWith('/panel/api/v1/provider/test'))
    await again.getByRole('button', { name: 'Test', exact: true }).click()
    expect(TestResult.parse(await (await self).json()).recorded).toBe(true)
    await again.getByRole('button', { name: 'Cancel', exact: true }).click()
    const view = await page.request.get('/panel/api/v1/provider')
    expect(ProviderView.parse(await view.json()).json_mode).toBeTruthy()
    expect(bodies.length).toBeGreaterThan(5)
    expect(bodies.some((b) => b.includes(TOKEN) || b.includes('wrong-key'))).toBe(false)
  })

  test('the settings beside it save as the registry says and survive a reload', async ({
    page,
  }) => {
    await signIn(page)
    const post = (name: string) =>
      page.waitForResponse(
        (r) =>
          r.url().endsWith('/panel/api/v1/settings') &&
          r.request().method() === 'POST' &&
          r.request().postData()?.includes(`"${name}"`) === true,
      )
    let saving = post('npc-llm-play')
    await page.getByLabel('How NPCs play', { exact: true }).click()
    await page.getByRole('option', { name: 'Guided by the model', exact: true }).click()
    expect((await saving).status()).toBe(200)
    saving = post('npc-llm-chat')
    await page.getByLabel('NPCs talk with the model').click()
    expect((await saving).status()).toBe(200)
    await expect(page.getByLabel('NPCs talk with the model')).toBeChecked()

    await page.getByRole('button', { name: 'Choose…', exact: true }).click()
    const picker = page.getByRole('dialog', { name: 'Which NPCs', exact: true })
    await picker.getByLabel('Every NPC, those an update adds too').uncheck()
    await expect(picker.getByRole('button', { name: 'Save', exact: true })).toBeDisabled()
    await picker.getByLabel('Dartz', { exact: true }).check()
    await picker.getByLabel('Seto Kaiba', { exact: true }).check()
    expect(await axe(page)).toEqual([])
    saving = post('npc-llm-npcs')
    await picker.getByRole('button', { name: 'Save', exact: true }).click()
    expect((await saving).status()).toBe(200)
    await expect(page.getByTestId('chosen-npcs')).toHaveText('Seto Kaiba and Dartz.')

    await page
      .getByTestId('setting-npc-llm-limits')
      .getByRole('button', { name: 'Change…', exact: true })
      .click()
    const limits = page.getByRole('dialog', { name: 'Limits', exact: true })
    await limits.getByLabel('The model’s weight', { exact: true }).fill('70')
    await limits.getByLabel('One move', { exact: true }).fill('0')
    await expect(limits.getByRole('button', { name: 'Save', exact: true })).toBeDisabled()
    await limits.getByLabel('One move', { exact: true }).fill('20')
    saving = post('npc-llm-blend')
    await limits.getByRole('button', { name: 'Save', exact: true }).click()
    expect((await saving).status()).toBe(200)
    await expect(limits).not.toBeVisible()

    await page.reload()
    await expect(page.getByLabel('How NPCs play', { exact: true })).toHaveText(
      'Guided by the model',
    )
    await expect(page.getByLabel('NPCs talk with the model')).toBeChecked()
    await expect(page.getByTestId('chosen-npcs')).toHaveText('Seto Kaiba and Dartz.')
    const list = SettingsList.parse(await (await page.request.get('/panel/api/v1/settings')).json())
    expect(list.settings.find((s) => s.name === 'npc-llm-blend')?.value).toBe('70')
    expect(list.settings.find((s) => s.name === 'npc-llm-seconds')?.overridden).toBe(false)
    // The calls and changes are in the audit log, the token is not.
    const audit = await (await page.request.get('/panel/api/v1/audit?limit=100')).text()
    expect(audit).toContain('provider-test')
    expect(audit).toContain('set-provider')
    expect(audit).not.toContain(TOKEN)
  })

  test('a moderator is told it is for administrators', async ({ page }) => {
    await signIn(page, 'TestModerator')
    await expect(page.getByText('Only administrators set up the language model.')).toBeVisible()
    await expect(page.getByRole('button', { name: /Set up|Change/ })).toHaveCount(0)
    expect((await page.request.get('/panel/api/v1/provider')).status()).toBe(403)
  })

  test('removing the provider asks first and hides the settings', async ({ page }) => {
    await signIn(page)
    await page.getByRole('button', { name: 'Change…', exact: true }).first().click()
    const dialog = page.getByRole('dialog', { name: 'Language model', exact: true })
    await dialog.getByRole('button', { name: 'Remove…', exact: true }).click()
    await expect(dialog.getByText('Remove it and its key?')).toBeVisible()
    const removed = page.waitForResponse(
      (r) => r.url().endsWith('/panel/api/v1/provider') && r.request().method() === 'POST',
    )
    await dialog.getByRole('button', { name: 'Remove', exact: true }).click()
    expect(ProviderResult.parse(await (await removed).json()).provider.configured).toBe(false)
    await expect(page.getByText('None: NPCs play and speak as before')).toBeVisible()
    await expect(page.getByRole('heading', { name: 'How NPCs use it' })).toHaveCount(0)
  })
})
