import { expect } from '@playwright/test';
import { test } from './utils/fixtures';

test('it previews a pasted link and downloads it', async ({ page }) => {
  await page.goto('/');
  await page.fill('#link-input', 'https://www.youtube.com/watch?v=abc');
  await page.keyboard.press('Enter');

  await expect(page.getByRole('heading', { name: 'Test Video' })).toBeVisible();
  await expect(page.getByText('Test Channel')).toBeVisible();
  await page.getByRole('button', { name: 'Download', exact: true }).click();

  await expect(page.getByText('Show in folder')).toBeVisible({ timeout: 10_000 });
});

test('it explains unsupported links', async ({ page }) => {
  await page.goto('/');
  await page.fill('#link-input', 'https://www.reddit.com/r/videos/abc');
  await page.keyboard.press('Enter');
  await expect(page.getByText('Reddit isn\'t supported yet.')).toBeVisible();
});

test('it highlights the detected platform', async ({ page }) => {
  await page.goto('/');
  await page.fill('#link-input', 'https://vimeo.com/123');
  await expect(page.getByRole('button', { name: 'Vimeo' })).toHaveAttribute('aria-pressed', 'true');
});

test('it lists every other supported site in a searchable sheet', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: /more$/ }).click();
  const dialog = page.getByRole('dialog', { name: 'Supported sites' });
  await expect(dialog).toBeVisible();
  await page.getByPlaceholder('Search sites').fill('tumblr');
  await expect(dialog.getByText('Tumblr', { exact: true })).toBeVisible();
  await page.getByPlaceholder('Search sites').fill('pornhub');
  await expect(dialog.getByText('No matching sites.')).toBeVisible();
  await dialog.getByText('Show adult sites').click();
  await expect(dialog.getByText('PornHub', { exact: true })).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
});

test('it recognises a non-chip site', async ({ page }) => {
  await page.goto('/');
  await page.fill('#link-input', 'https://www.dailymotion.com/video/x8abc');
  await expect(page.getByLabel('Dailymotion')).toBeVisible();
});
