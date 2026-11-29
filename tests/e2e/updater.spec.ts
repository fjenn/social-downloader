import { expect } from '@playwright/test';
import { test } from './utils/fixtures';

test.describe('after the app updated itself', () => {
  test.use({
    mockData: [{ updater: { notice: '1.2.3' } }, { scope: 'test' }],
  });

  test('it shows a short toast', async ({ page }) => {
    await page.goto('/');
    await expect(page.getByText('Updated to v1.2.3')).toBeVisible();
  });
});

test.describe('without an update', () => {
  test('it shows no update toast', async ({ page }) => {
    await page.goto('/');
    await expect(page.getByText(/Updated to v/)).toHaveCount(0);
  });
});
