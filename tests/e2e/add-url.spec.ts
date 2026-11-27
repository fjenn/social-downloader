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
