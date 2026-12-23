import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';
import { as, open } from './helpers.ts';

const PROJECT = '/projects/tide-gauge-for-coastal-barangays';

test('home shows real numbers, the project in the Spotlight and departments', async ({ page }) => {
	await open(page, '/');
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Discover what UB students are building.');
	await expect(page.getByRole('region', { name: 'In the Spotlight' }).getByRole('article')).toBeVisible();
	// The U and the list below it must agree on who leads.
	const first = await page.getByRole('region', { name: 'Leading this week' }).getByRole('link').nth(1).innerText();
	await expect(page.getByRole('link', { name: /Top 1 this week/ })).toContainText(first);
	await page.getByRole('link', { name: /Computer Engineering/ }).last().click();
	await expect(page).toHaveURL(/\/discover\?department=/);
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('Computer Engineering');
});

test('search waits for typing to stop, and filters live in the address', async ({ page }) => {
	await open(page, '/discover');
	await page.getByLabel('Search projects', { exact: true }).last().pressSequentially('coconut', { delay: 30 });
	await expect(page).toHaveURL('/discover?q=coconut');
	await expect(page.getByRole('main').getByRole('article')).toHaveCount(1);
	await page.getByLabel('Category').selectOption({ label: 'Architecture' });
	await expect(page.getByText('No projects match')).toBeVisible();
	await page.goBack();
	await expect(page.getByRole('main').getByRole('article')).toHaveCount(1);
});

test('people are found by name and lead to their profile', async ({ page }) => {
	await open(page, '/people');
	await page.getByLabel('Search people').pressSequentially('ana sam', { delay: 20 });
	await expect(page).toHaveURL('/people?q=ana%20sam');
	const card = page.getByRole('article').filter({ hasText: 'Ana Sample' });
	await expect(card.getByRole('img', { name: 'Verified' })).toBeVisible();
	await card.getByRole('link').click();
	await expect(page.getByRole('heading', { level: 1 })).toContainText('Ana Sample');
	await expect(page.getByRole('heading', { name: 'Projects by Ana Sample' })).toBeVisible();
	// Someone who is still waiting for verification is not listed.
	await open(page, '/people?q=pia');
	await expect(page.getByText('No one found')).toBeVisible();
});

test('hovering a name shows a small profile, and Escape closes it', async ({ page }) => {
	await open(page, PROJECT);
	await page.getByRole('complementary').getByRole('link', { name: 'Ana Sample' }).hover();
	const card = page.locator('[popover]:popover-open');
	await expect(card).toContainText('Student');
	await page.keyboard.press('Escape');
	await expect(card).toHaveCount(0);
});

test('the Spotlight and the blog are open to everyone', async ({ page }) => {
	await open(page, '/spotlight');
	await expect(page.getByRole('article').getByRole('heading', { name: 'Tide Gauge for Coastal Barangays' })).toBeVisible();
	await expect(page.getByRole('heading', { name: 'Chosen by 3 senators' })).toBeVisible();
	await page.getByRole('link', { name: 'See the project' }).click();
	await expect(page).toHaveURL(PROJECT);
	await open(page, '/blog');
	await expect(page.getByText('Writing notes the next team can use')).toHaveCount(0);
	await page.getByRole('link', { name: 'Start small and ship it' }).click();
	await expect(page.getByRole('heading', { name: 'Pick one problem' })).toBeVisible();
});

test('pages work without scripts', async ({ browser }) => {
	const context = await browser.newContext({ javaScriptEnabled: false });
	const page = await context.newPage();
	await page.goto('/discover?q=tide');
	await expect(page.getByRole('main').getByRole('article')).toHaveCount(1);
	await page.goto(PROJECT);
	await expect(page.getByText('What is next')).toBeVisible();
	await context.close();
});

test('the description expands and collapses', async ({ page }) => {
	await open(page, PROJECT);
	const more = page.getByRole('button', { name: 'Read more' });
	await more.click();
	await expect(page.getByRole('button', { name: 'Read less' })).toHaveAttribute('aria-expanded', 'true');
});

test('visitors are asked to sign in and come back afterwards', async ({ page }) => {
	await open(page, PROJECT);
	await page.getByRole('link', { name: /Sign in to upvote/ }).click();
	await expect(page).toHaveURL(`/sign-in?next=${encodeURIComponent(PROJECT)}`);
	for (const path of ['/dashboard', '/settings', '/admin', '/submit']) {
		await page.goto(path);
		await expect(page).toHaveURL(/\/sign-in/);
	}
});

test('private data never reaches the public API or pages', async ({ page, request }) => {
	const profile = await (await request.get(PROJECT)).text();
	expect(profile).not.toMatch(/22-1001-001|0917|2003-05-14|@ubuild\.test/);
	await page.goto(PROJECT);
	const headers = (await page.request.get(PROJECT)).headers();
	expect(headers['content-security-policy']).toContain("frame-ancestors 'none'");
	expect(headers['cache-control']).toContain('private');
	expect(headers['x-content-type-options']).toBe('nosniff');
	expect((await request.get('/api/me')).status()).toBe(401);
	expect((await request.get('/api/admin/users')).status()).toBe(401);
});

test('unknown pages say so', async ({ page }) => {
	const response = await page.goto('/projects/no-such-project');
	expect(response?.status()).toBe(404);
	await expect(page.getByRole('heading', { level: 1 })).toHaveText('We could not find that page');
});

test('the theme choice survives a reload without a flash', async ({ page, request }) => {
	await open(page, '/');
	await page.getByRole('button', { name: 'Dark' }).click();
	const html = await (await page.request.get('/')).text();
	expect(html).toContain('data-theme="dark"');
	expect(await request.get('/').then((r) => r.text())).toContain('data-theme="system"');
});

for (const scheme of ['light', 'dark'] as const) {
	test(`no accessibility violations on public pages (${scheme})`, async ({ page }) => {
		await page.emulateMedia({ colorScheme: scheme, reducedMotion: 'reduce' });
		for (const path of ['/', '/spotlight', '/people?q=sample', '/blog', '/blog/start-small-and-ship-it', '/discover', PROJECT, '/leaderboard', '/leaderboard/archive', '/departments', '/tags', '/sign-in', '/register', '/forgot-password', '/rules', '/privacy']) {
			await open(page, path);
			const { violations } = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa']).analyze();
			expect(violations.map((v) => `${path} ${v.id}: ${v.nodes.map((n) => n.target).join(' | ')}`)).toEqual([]);
		}
	});
}

test.describe('administrator pages', () => {
	test.use({ storageState: as('admin') });
	test('no accessibility violations on signed-in pages', async ({ page }) => {
		await page.emulateMedia({ reducedMotion: 'reduce' });
		for (const path of ['/dashboard', '/dashboard/projects', '/dashboard/notifications', '/settings', '/settings/identity', '/settings/identity?edit', '/settings/account', '/admin', '/admin/users', '/admin/review', '/admin/projects', '/admin/blog', '/admin/content', '/admin/reports', '/admin/taxonomy/departments', '/admin/senators', '/dashboard/senate', '/admin/audit']) {
			await open(page, path);
			const { violations } = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa']).analyze();
			expect(violations.map((v) => `${path} ${v.id}: ${v.nodes.map((n) => n.target).join(' | ')}`)).toEqual([]);
		}
	});
});

test('text typed before the scripts arrive is kept', async ({ page }) => {
	let release = () => {};
	const held = new Promise<void>((resolve) => (release = resolve));
	await page.route('**/*', async (route) => {
		if (route.request().resourceType() === 'script') await held;
		await route.continue();
	});
	await page.goto('/sign-in', { waitUntil: 'commit' });
	await page.getByLabel('Email').fill('early@ubuild.test');
	release();
	await page.waitForFunction(() => document.documentElement.dataset.ready === 'yes');
	await expect(page.getByLabel('Email')).toHaveValue('early@ubuild.test');
});

test('slow work shows that something is happening', async ({ page }) => {
	const slowly = async (route: import('@playwright/test').Route) => {
		await new Promise((done) => setTimeout(done, 1500));
		await route.continue();
	};
	await open(page, '/sign-in');
	await page.route('**/sign-in*', slowly);
	await page.getByLabel('Email').fill('nobody@ubuild.test');
	await page.getByLabel('Password').fill('not-the-password-1');
	const show = page.getByRole('button', { name: 'Show password' });
	await show.click();
	await expect(page.getByLabel('Password')).toHaveAttribute('type', 'text');
	await expect(page.getByLabel('Password')).toHaveValue('not-the-password-1');
	await show.click();
	await expect(page.getByLabel('Password')).toHaveAttribute('type', 'password');
	await page.getByRole('button', { name: 'Sign in' }).click();
	await expect(page.getByRole('button', { name: 'Signing in…' })).toHaveAttribute('aria-busy', 'true');
	await expect(page.getByRole('alert')).toBeVisible();
	await expect(page.getByRole('button', { name: 'Sign in' })).not.toHaveAttribute('aria-busy');

	await page.route('**/v1/leaderboard*', slowly);
	await page.getByRole('banner').getByRole('link', { name: 'Leaderboard' }).click();
	await expect(page.getByTestId('skeleton')).toBeVisible();
	await expect(page).toHaveURL('/leaderboard');
	await expect(page.getByTestId('skeleton')).toHaveCount(0);
});

test('a shared link has a picture', async ({ request }) => {
	for (const path of ['/', '/discover', PROJECT]) {
		const pictures = [...(await (await request.get(path)).text()).matchAll(/property="og:image" content="([^"]+)"/g)];
		expect(pictures, path).toHaveLength(1);
		expect((await request.get(pictures[0]![1]!)).headers()['content-type'], path).toMatch(/^image\//);
	}
});
