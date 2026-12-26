import { expect, test } from '@playwright/test';
import { as, open, RUN } from './helpers.ts';

// One story told in order: draft, team, review, changes, approval, private.
test.describe.configure({ mode: 'serial' });
const TITLE = `Rice Dryer Monitor ${RUN}`;
let draft = '';

/** A real picture, drawn by the browser itself. */
const picture = (page: import('@playwright/test').Page, color: string) =>
	page.evaluate((fill) => {
		const canvas = Object.assign(document.createElement('canvas'), { width: 1200, height: 800 });
		const paint = canvas.getContext('2d')!;
		paint.fillStyle = fill;
		paint.fillRect(0, 0, 1200, 800);
		paint.fillStyle = 'white';
		paint.fillRect(200, 200, 500, 300);
		return canvas.toDataURL('image/png').split(',')[1]!;
	}, color);

test('Dan writes a draft with links, video, tags and pictures', async ({ browser }) => {
	const context = await browser.newContext({ storageState: as('dan') });
	const page = await context.newPage();
	await open(page, '/submit');
	await page.getByLabel('Project title').fill(TITLE);
	await page.getByRole('button', { name: 'Start draft' }).click();
	await expect(page).toHaveURL(/\/dashboard\/projects\/[0-9a-f-]{36}/);
	draft = new URL(page.url()).pathname;
	await open(page, draft);

	await page.getByLabel('Short description').fill('Watches grain moisture and says when the dryer can stop.');
	await page.getByLabel('Full description').fill('## Why\n\nWet rice spoils.\n\n<script>alert(1)</script>\n\n- Moisture probe\n- Phone alert');
	await page.getByLabel('Category').selectOption({ label: 'IoT' });
	await page.getByLabel('Status').selectOption({ label: 'Prototype' });
	await page.getByLabel('Type').selectOption('team');
	await page.getByRole('button', { name: 'Save and continue' }).click();

	await page.getByLabel('YouTube video').fill('https://vimeo.com/123');
	await expect(page.getByText('This is not a YouTube video link.')).toBeVisible();
	await page.getByLabel('YouTube video').fill('https://www.youtube.com/watch?v=dQw4w9WgXcQ');
	await page.getByLabel('GitHub repo').fill('javascript:alert(1)');
	await page.getByLabel(/^Tags/).fill('ESP32,rice drying,');
	await page.getByRole('button', { name: 'Save and continue' }).click();
	await expect(page.getByText('Links must start with http:// or https://.')).toBeVisible();
	await page.getByLabel('GitHub repo').fill('https://github.com/example/dryer');
	await page.getByRole('button', { name: 'Save and continue' }).click();

	await expect(page.getByRole('heading', { name: 'Pictures' })).toBeVisible();
	const files = await Promise.all(['#1f3fae', '#17693e'].map(async (color, i) => ({ name: `shot-${i}.png`, mimeType: 'image/png', buffer: Buffer.from(await picture(page, color), 'base64') })));
	const logo = page.waitForResponse((r) => r.request().method() === 'PUT' && r.url().endsWith('/logo'));
	await page.getByLabel('Choose a logo').setInputFiles(files[0]!);
	expect((await logo).ok()).toBe(true);
	await expect(page.getByRole('button', { name: 'Change logo' })).toBeVisible();
	// A private draft's logo loads through this site, which knows who is asking.
	await expect.poll(() => page.locator('img[src*="/media/logos/"]').evaluate((img: HTMLImageElement) => img.naturalWidth)).toBeGreaterThan(0);
	const picker = page.getByLabel('Choose images');
	await picker.setInputFiles([...files, { name: 'fake.png', mimeType: 'image/png', buffer: Buffer.from('<svg onload=alert(1)>') }]);
	await expect(page.getByLabel('Description for blind visitors')).toHaveCount(2, { timeout: 20_000 });
	await expect(page.getByText(/^fake\.png:/)).toBeVisible();
	const saved = page.waitForResponse((r) => r.request().method() === 'PUT' && r.url().endsWith('/images'));
	await page.getByLabel('Description for blind visitors').first().fill('The probe inside a sack of rice');
	await page.getByLabel('Description for blind visitors').first().blur();
	expect((await saved).ok()).toBe(true);
	await page.getByRole('button', { name: 'Move image 2 up' }).click();
	await expect(page.getByLabel('Description for blind visitors').nth(1)).toHaveValue('The probe inside a sack of rice');
	await context.close();
});

test('Dan invites Ana, who sees it and accepts', async ({ browser }) => {
	const dan = await browser.newContext({ storageState: as('dan') });
	const page = await dan.newPage();
	await open(page, draft);
	await page.getByLabel('Invite a contributor').fill('Ana Sam');
	await page.getByRole('button', { name: 'Choose Ana Sample' }).click();
	await page.getByLabel('Role on the project').fill('Firmware');
	await page.getByRole('button', { name: 'Send invitation' }).click();
	await expect(page.getByText('Invitation sent', { exact: true })).toBeVisible();
	await dan.close();

	const ana = await browser.newContext({ storageState: as('ana') });
	const other = await ana.newPage();
	await open(other, '/dashboard/invitations');
	const row = other.getByRole('listitem').filter({ hasText: TITLE });
	await row.getByRole('button', { name: 'Accept' }).click();
	await expect(row).toHaveCount(0);
	await other.goto('/dashboard/projects?show=collaborations');
	await expect(other.getByRole('link', { name: TITLE })).toBeVisible();
	await ana.close();
});

test('nobody else can open the draft', async ({ browser }) => {
	const context = await browser.newContext({ storageState: as('cara') });
	const page = await context.newPage();
	expect((await page.goto(draft))?.status()).toBe(404);
	expect((await page.goto(`${draft}/preview`))?.status()).toBe(404);
	await context.close();
});

test('the moderator asks for changes, Dan fixes them, the moderator approves', async ({ browser }) => {
	const dan = await (await browser.newContext({ storageState: as('dan') })).newPage();
	const mod = await (await browser.newContext({ storageState: as('moderator') })).newPage();
	const submit = async () => {
		await dan.getByRole('button', { name: 'Check and submit' }).click();
		await dan.getByRole('button', { name: 'Submit for review' }).click();
		await expect(dan.getByText('Waiting for review')).toBeVisible();
	};
	await open(dan, draft);
	await submit();

	await open(mod, '/admin/review');
	await mod.getByRole('link', { name: TITLE }).click();
	await expect(mod.getByRole('button', { name: 'Play video' })).toBeVisible();
	await expect(mod.locator('.prose script')).toHaveCount(0);
	const shot = mod.getByAltText('The probe inside a sack of rice');
	await shot.scrollIntoViewIfNeeded();
	await expect.poll(() => shot.evaluate((img: HTMLImageElement) => img.naturalWidth)).toBeGreaterThan(0);
	await mod.getByRole('button', { name: 'Request changes' }).click();
	await mod.getByLabel('What needs to change?').fill('Say how you calibrated the probe.');
	await mod.getByRole('button', { name: 'Send back' }).click();
	await expect(mod).toHaveURL('/admin/review');

	await open(dan, draft);
	await expect(dan.getByText('Say how you calibrated the probe.')).toBeVisible();
	await dan.getByLabel('Full description').fill('## Why\n\nWet rice spoils.\n\nWe calibrated the probe against an oven test.');
	await dan.getByRole('button', { name: 'Save draft' }).click();
	await expect(dan.getByText('Draft saved.')).toBeVisible();
	await submit();

	// The moderator still has the review page open: the project pops up and joins the list by itself.
	await expect(mod.getByRole('region', { name: 'Messages' }).getByText(`${TITLE} is waiting for review.`)).toBeVisible();
	await mod.getByRole('main').getByRole('link', { name: TITLE }).click();
	await mod.getByRole('button', { name: 'Approve and publish' }).click();
	await expect(mod).toHaveURL('/admin/review');
});

test('the published page shows everything, and the gallery works from the keyboard', async ({ page }) => {
	await open(page, `/discover?q=${encodeURIComponent(TITLE)}`);
	await page.getByRole('main').getByRole('link', { name: TITLE }).click();
	await expect(page.getByRole('heading', { level: 1 })).toHaveText(TITLE);
	await expect(page.getByText('We calibrated the probe against an oven test.')).toBeVisible();
	await expect(page.getByRole('complementary').getByText('Firmware')).toBeVisible();
	// Ana's department came with her.
	await expect(page.getByRole('main').getByText('Computer Engineering').first()).toBeAttached();
	await page.waitForFunction(() => document.documentElement.dataset.ready === 'yes');
	await page.getByRole('button', { name: /Open larger/ }).first().click();
	const lightbox = page.getByRole('dialog', { name: /Screenshots of/ });
	await expect(lightbox.getByText('1 of 2')).toBeVisible();
	await page.keyboard.press('ArrowRight');
	await expect(lightbox.getByText('2 of 2')).toBeVisible();
	const big = lightbox.getByRole('img');
	await expect.poll(() => big.evaluate((img: HTMLImageElement) => img.naturalWidth)).toBeGreaterThan(600);
	await page.keyboard.press('Escape');
	await expect(lightbox).toBeHidden();
});

test('an edit waits for review while the old version stays online; making it private hides it', async ({ browser }) => {
	const dan = await (await browser.newContext({ storageState: as('dan') })).newPage();
	await open(dan, draft);
	await dan.getByRole('button', { name: 'Edit project' }).click();
	await dan.getByLabel('Short description').fill('A new sentence nobody approved yet.');
	await dan.getByRole('button', { name: 'Save draft' }).click();
	await expect(dan.getByText('Draft saved.')).toBeVisible();
	const address = await dan.getByRole('link', { name: 'View public page' }).getAttribute('href');
	const visitor = await (await browser.newContext()).newPage();
	await visitor.goto(address!);
	await expect(visitor.getByText('Watches grain moisture').first()).toBeVisible();
	const hide = async () => {
		await dan.getByRole('button', { name: 'Make private' }).click();
		await dan.getByRole('dialog').getByRole('button', { name: 'Make private' }).click();
		await expect(dan.getByRole('heading', { name: 'Visibility: Private' })).toBeVisible();
	};
	await hide();
	expect((await visitor.goto(address!))?.status()).toBe(404);
	await dan.getByRole('button', { name: 'Make public' }).click();
	await expect(dan.getByRole('heading', { name: 'Visibility: Public' })).toBeVisible();
	expect((await visitor.goto(address!))?.status()).toBe(200);
	await hide(); // so it does not turn up in the tests below
});

test('the collaboration mark opens everyone on the project', async ({ page }) => {
	await open(page, '/projects/tide-gauge-for-coastal-barangays');
	await page.getByRole('button', { name: /^Collaboration of 2 people/ }).click();
	const list = page.getByRole('dialog', { name: 'Collaborators' });
	await expect(list.getByRole('listitem')).toHaveCount(2);
	await list.getByRole('link', { name: /^Profile of/ }).last().click();
	await expect(page).toHaveURL(/\/u\//);
	await expect(list).toBeHidden();
	// On a card it opens the list, not the project.
	await open(page, '/discover?q=tide+gauge');
	await page.getByRole('button', { name: /^Collaboration of 2 people/ }).first().click();
	await expect(list).toBeVisible();
	await expect(page).toHaveURL(/\/discover/);
});

test('the main administrator publishes without a review', async ({ browser }) => {
	const page = await (await browser.newContext({ storageState: as('admin') })).newPage();
	await open(page, '/submit');
	await page.getByLabel('Project title').fill(`Straight Online ${RUN}`);
	await page.getByRole('button', { name: 'Start draft' }).click();
	await expect(page).toHaveURL(/\/dashboard\/projects\/[0-9a-f-]{36}/);
	await open(page, new URL(page.url()).pathname);
	await page.getByLabel('Short description').fill('Goes online at once.');
	await page.getByLabel('Full description').fill('Nobody has to look at it first.');
	await page.getByLabel('Category').selectOption({ label: 'IoT' });
	await page.getByLabel('Status').selectOption({ label: 'Prototype' });
	await page.getByRole('button', { name: 'Check and submit' }).click();
	await page.getByRole('button', { name: 'Publish now' }).click();
	await expect(page.getByText('Published. It is online now.')).toBeVisible();
	await page.getByRole('link', { name: 'View public page' }).click();
	await expect(page.getByRole('heading', { level: 1 })).toHaveText(`Straight Online ${RUN}`);
	await page.context().close();
});

test('the main administrator appoints a senator, who votes for the Spotlight', async ({ browser }) => {
	const boss = await (await browser.newContext({ storageState: as('admin') })).newPage();
	await open(boss, '/admin/senators');
	const seat = boss.getByRole('region', { name: 'Seats' }).getByRole('listitem').filter({ hasText: 'Ben Sample' });
	await expect(seat).toHaveCount(0);
	await boss.getByLabel('Appoint a senator', { exact: true }).last().fill('Ben Sam');
	await boss.getByRole('button', { name: 'Appoint Ben Sample' }).click();
	await expect(seat).toBeVisible();

	const ben = await (await browser.newContext({ storageState: as('ben') })).newPage();
	await open(ben, '/dashboard/notifications');
	await ben.getByRole('main').getByRole('link', { name: /You are now a UBuild senator/ }).first().click();
	await expect(ben).toHaveURL('/dashboard/senate');
	await ben.getByLabel('Search projects').fill('tide gauge');
	await expect(ben.getByRole('listitem').filter({ hasText: 'Tide Gauge' }).getByText('Your project', { exact: true })).toBeVisible(); // nobody votes for their own
	for (const title of ['Bamboo Covered Court', 'Jeepney Route Finder']) {
		await ben.getByLabel('Search projects').fill(title);
		await ben.getByRole('button', { name: `Vote for ${title}` }).click();
		await expect(ben.getByRole('region', { name: 'Your vote this week' }).getByRole('link', { name: title })).toBeVisible();
	}

	await seat.getByRole('button', { name: 'Remove' }).click();
	await boss.getByRole('dialog').getByRole('button', { name: 'Remove' }).click();
	await expect(seat).toHaveCount(0);
	expect((await ben.goto('/dashboard/senate'))?.status()).toBe(403);
	await boss.context().close();
	await ben.context().close();
});
