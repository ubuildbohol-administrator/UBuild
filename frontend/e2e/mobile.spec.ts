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
	test('the You tab leads to every page of yours and back', async ({ page }) => {
		await open(page, '/');
		await page.getByRole('navigation', { name: 'Tabs' }).getByRole('link', { name: 'You' }).click();
		for (const [row, address] of [['My projects', '/dashboard/projects'], ['Account and security', '/settings/account']] as const) {
			await page.getByRole('link', { name: row }).click();
			await expect(page).toHaveURL(address);
			await page.getByRole('link', { name: 'You', exact: true }).first().click();
			await expect(page).toHaveURL('/dashboard');
		}
		await expect(page.getByRole('button', { name: 'Sign out' })).toBeVisible();
		await page.getByRole('link', { name: 'See your public profile' }).click();
		await expect(page).toHaveURL(/\/u\//);
	});
	test('notifications open with the same space on both sides', async ({ page }) => {
		await open(page, '/');
		await page.getByRole('button', { name: /^Notifications/ }).click();
		const menu = page.getByRole('menu');
		await expect(menu.getByRole('link', { name: 'See all notifications' })).toBeVisible();
		const space = () => menu.evaluate((el) => { const box = el.getBoundingClientRect(); return [Math.round(box.left), Math.round(document.documentElement.clientWidth - box.right)]; });
		await expect.poll(space).toEqual([16, 16]);
	});
	test('dashboard and administration fit the screen', async ({ page }) => {
		for (const path of ['/dashboard', '/dashboard/projects', '/settings', '/settings/account', '/admin', '/admin/users', '/admin/review', '/admin/projects', '/admin/senators', '/dashboard/senate', '/admin/blog', '/admin/audit']) {
			await page.goto(path);
			expect(await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth), path).toBeLessThanOrEqual(0);
		}
	});
});
test('works like an app: tabs, no pinch zoom, installable, and a page for no connection', async ({ page, context }) => {
	await open(page, '/');
	const tabs = page.getByRole('navigation', { name: 'Tabs' });
	await tabs.getByRole('link', { name: 'Ranking' }).click();
	await expect(page).toHaveURL('/leaderboard');
	await expect(tabs.getByRole('link', { name: 'Ranking' })).toHaveAttribute('aria-current', 'page');
	expect(await page.evaluate(() => getComputedStyle(document.documentElement).touchAction)).toBe('pan-x pan-y');

	await page.locator('summary', { hasText: 'Menu' }).click();
	await page.getByRole('button', { name: 'Install the app' }).click();
	await expect(page.getByRole('dialog', { name: 'Put UBuild on your home screen' })).toBeVisible();

	const manifest = await (await page.request.get('/manifest.webmanifest')).json();
	expect(manifest.display).toBe('standalone');
	for (const { src } of manifest.icons) expect((await page.request.get(src)).headers()['content-type'], src).toBe('image/png');

	await page.evaluate(() => navigator.serviceWorker.ready);
	await context.setOffline(true);
	await page.goto('/people');
	await expect(page.getByRole('heading', { name: 'You are offline' })).toBeVisible();
	await context.setOffline(false);
	await page.getByRole('link', { name: 'Try again' }).click();
	await expect(page.getByRole('heading', { name: 'People' })).toBeVisible();
	// Nothing personal is kept: the offline page is the only thing stored.
	expect(await page.evaluate(async () => (await Promise.all((await caches.keys()).map(async (key) => (await (await caches.open(key)).keys()).map((r) => new URL(r.url).pathname)))).flat())).toEqual(['/offline.html']);
});
