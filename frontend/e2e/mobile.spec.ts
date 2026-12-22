import { expect, test } from '@playwright/test';
import { as, open } from './helpers.ts';

const PROJECT = '/projects/tide-gauge-for-coastal-barangays';

/** Fills every shortened text with a long one: real titles and names can be up to 100 characters. */
const stretch = () => document.querySelectorAll('.truncate').forEach((e) => { if (!e.children.length) e.textContent = 'A long title or name '.repeat(5); });

test('nothing scrolls sideways', async ({ page }) => {
	for (const path of ['/', '/discover', PROJECT, '/leaderboard', '/leaderboard?period=rated', '/leaderboard/archive', '/departments', '/tags', '/spotlight', '/people?q=sample', '/blog', '/blog/start-small-and-ship-it', '/sign-in', '/register', '/rules', '/privacy', '/u/nobody']) {
		await open(page, path);
		await page.evaluate(stretch);
		expect(await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth), path).toBeLessThanOrEqual(0);
	}
});
test('the menu opens and closes on navigation', async ({ page }) => {
	await open(page, '/');
	await page.locator('summary', { hasText: 'Menu' }).click();
	await page.getByRole('navigation', { name: 'Mobile' }).getByRole('link', { name: 'Leaderboard' }).click();
	await expect(page).toHaveURL('/leaderboard');
	await expect(page.getByRole('navigation', { name: 'Mobile' })).toBeHidden();
});
test('the upvote button is near the top of a project', async ({ page }) => {
	await open(page, PROJECT);
	await expect(page.getByRole('link', { name: /Sign in to upvote/ }).first()).toBeInViewport();
});
test.describe('signed in', () => {
	test.use({ storageState: as('admin') });
	test('dashboard and administration fit the screen', async ({ page }) => {
		for (const path of ['/dashboard', '/dashboard/projects', '/settings', '/settings/account', '/admin', '/admin/users', '/admin/projects', '/admin/blog', '/admin/audit']) {
			await page.goto(path);
			expect(await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth), path).toBeLessThanOrEqual(0);
		}
	});
});
