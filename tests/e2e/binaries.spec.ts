import { expect } from '@playwright/test';
import { test } from './utils/fixtures';

test.describe('when it has missing binaries', () => {
  test.use({
    mockData: [{
      binaries: {
        check: ['yt-dlp'],
        ensure: true,
      },
    }, { scope: 'test' }],
  });

  test('it shows progress when installing the binary', async ({ page }) => {
    await page.clock.install({ time: new Date('2025-09-15T21:30:00') });
    await page.clock.pauseAt(new Date('2025-09-15T21:45:00'));

    await page.goto('/');

    await expect(page.getByText('Getting ready')).toBeVisible();
    await page.clock.runFor(1000);

    await expect(page.getByText('50%')).toBeVisible();
    await page.clock.runFor(3000);
    await page.clock.resume();

    await expect(page).toHaveURL('/');
  });
});
