import { expect, test } from '@playwright/test'
import type { Page } from '@playwright/test'
import AxeBuilder from '@axe-core/playwright'
import { DeletePlayerResponse } from '../src/api/generated/validation/schemas'

async function openAccount(page: Page, account: string, user = 'TestAdmin') {
  await page.goto('/accounts')
  await page.getByLabel('User ID', { exact: true }).fill(user)
  await page.getByLabel('Password', { exact: true }).fill('DashboardDemo123!')
  await page.getByRole('button', { name: 'Sign in', exact: true }).click()
  await page.getByRole('link', { name: `View account ${account}`, exact: true }).click()
  await expect(page.getByRole('heading', { name: account, level: 1, exact: true })).toBeVisible()
}

test('a player is renamed, then deleted once through a lost answer and a reload', async ({
  page,
}) => {
  await openAccount(page, 'TestPlayerDeletion')
  await page.getByRole('button', { name: 'Rename DeleteMe', exact: true }).click()
  const rename = page.getByRole('dialog', { name: 'Rename player', exact: true })
  await rename.getByLabel('Player name').fill('testadmin')
  await rename.getByRole('button', { name: 'Save name', exact: true }).click()
  await expect(rename.getByRole('alert')).toContainText('That player name is already taken.')
  await rename.getByLabel('Player name').fill('DeleteMeNow')
  await rename.getByRole('button', { name: 'Save name', exact: true }).click()
  await expect(page.getByRole('heading', { name: 'DeleteMeNow', exact: true })).toBeVisible()

  await page.getByRole('button', { name: 'Delete DeleteMeNow', exact: true }).click()
  let dialog = page.getByRole('dialog', { name: 'Delete DeleteMeNow', exact: true })
  await expect(dialog).toContainText('This cannot be undone')
  await expect(dialog).toContainText('a team they lead is disbanded')
  const number = (await dialog.innerText()).match(/Player #(\d+)/)![1]
  const submit = dialog.getByRole('button', { name: 'Delete player permanently', exact: true })
  await dialog.getByLabel(`Type ${number} to confirm deletion`).fill('0')
  await expect(submit).toBeDisabled()
  await dialog.getByLabel(`Type ${number} to confirm deletion`).fill(number)
  expect(
    (await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze()).violations,
  ).toEqual([])
  const ids: string[] = []
  await page.route('**/panel/api/v1/accounts/players/delete', async (route) => {
    ids.push(route.request().headers()['idempotency-key'])
    const response = await route.fetch()
    DeletePlayerResponse.parse(await response.json())
    return ids.length === 1 ? route.abort('failed') : route.fulfill({ response })
  })
  await submit.click()
  await expect(dialog.getByRole('alert')).toContainText('Could not confirm deletion')
  await page.reload()
  await page.getByRole('button', { name: 'Resume player deletion', exact: true }).click()
  dialog = page.getByRole('dialog', { name: `Delete player #${number}`, exact: true })
  await dialog.getByRole('button', { name: 'Retry same deletion', exact: true }).click()
  await expect(dialog.getByRole('status')).toContainText('was deleted')
  expect(ids).toEqual([ids[0], ids[0]])
  await dialog.getByRole('button', { name: 'Done', exact: true }).click()
  await expect(page.getByRole('heading', { name: 'DeleteMeNow', exact: true })).toHaveCount(0)
  await expect(
    page.getByRole('button', { name: 'Resume player deletion', exact: true }),
  ).toHaveCount(0)
  // One player is left, and an account keeps at least one.
  await expect(
    page.getByRole('button', { name: 'Delete TestPlayerDeletion', exact: true }),
  ).toBeDisabled()
})

test('moderators rename players but are not offered their deletion', async ({ page }) => {
  await openAccount(page, 'TestPlayer', 'TestModerator')
  await expect(page.getByRole('button', { name: 'Rename TestPlayer', exact: true })).toBeEnabled()
  await expect(page.getByRole('button', { name: 'Delete TestPlayer', exact: true })).toHaveCount(0)
})
