import { readFile } from 'node:fs/promises';
import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import { as, open, RUN } from './helpers.ts';

const MAIL = process.env.E2E_MAIL ?? 'http://localhost:54324';
const digits = String(Date.now()).slice(-9);

/** The link in the newest email to this address. */
async function link(request: APIRequestContext, to: string, kind: string) {
	let found = '';
	await expect
		.poll(async () => {
			const { messages } = await (await request.get(`${MAIL}/api/v1/search?query=${encodeURIComponent(`to:${to}`)}`)).json();
			for (const { ID } of messages) {
				const { HTML } = await (await request.get(`${MAIL}/api/v1/message/${ID}`)).json();
				found = /href="([^"]*auth\/confirm[^"]*)"/.exec(HTML)?.[1]?.replaceAll('&amp;', '&') ?? '';
				if (found.includes(`type=${kind}`)) return true;
			}
			return false;
		})
		.toBe(true);
	const url = new URL(found);
	return url.pathname + url.search;
}

/** The newest sign-in code sent to this address, other than the ones already used. */
async function codeFor(request: APIRequestContext, to: string, used: string[] = []) {
	let code = '';
	await expect
		.poll(async () => {
			const { messages } = await (await request.get(`${MAIL}/api/v1/search?query=${encodeURIComponent(`to:${to} subject:"sign-in code"`)}`)).json();
			if (!messages[0]) return '';
			const { HTML } = await (await request.get(`${MAIL}/api/v1/message/${messages[0].ID}`)).json();
			code = />(\d{6,})</.exec(HTML)?.[1] ?? '';
			return used.includes(code) ? '' : code;
		})
		.not.toBe('');
	return code;
}

test('register, confirm, get verified, reset the password, ask for deletion', async ({ page, request, browser }) => {
	test.setTimeout(150_000);
	const email = `new-${RUN}@ubuild.test`;
	const surname = `Tester ${RUN.replace(/\d/g, (d) => 'abcdefghij'[Number(d)]!)}`; // names refuse digits
	const first = 'wiggd872qaymu';
	const second = 'notabot@214';
	await open(page, '/register');
	await page.getByLabel('First name').fill('Nena');
	await page.getByLabel('Surname').fill(surname);
	await page.getByLabel('Birthdate', { exact: true }).fill('2004-02-29');
	await page.getByRole('textbox', { name: 'Phone number' }).fill('0917 555 0000');
	await page.getByRole('textbox', { name: 'Student ID' }).pressSequentially(digits.slice(0, 8));
	await expect(page.getByRole('textbox', { name: 'Student ID' })).toHaveValue(`${digits.slice(0, 2)}-${digits.slice(2, 6)}-${digits.slice(6, 8)}`);
	await page.getByLabel('Department').selectOption({ label: 'Computer Science' });
	await page.getByLabel('Email').fill(email);
	await page.getByLabel('Password', { exact: true }).fill(first);
	await page.getByLabel('Confirm password').fill(`${first}x`);
	await page.getByRole('checkbox').check();
	const create = page.getByRole('button', { name: 'Create account' });
	await create.click();
	await expect(page.getByText('The passwords are not the same.')).toBeVisible();
	await page.getByLabel('Confirm password').fill(first);
	await create.click();
	await expect(page.getByText(/nine digits/)).toBeVisible();
	await page.getByRole('textbox', { name: 'Student ID' }).fill(digits);
	await create.click();
	await expect(page.getByRole('heading', { name: 'Almost done' })).toBeVisible();

	await page.goto(await link(request, email, 'email'));
	await expect(page).toHaveURL('/dashboard');
	await expect(page.getByText('waiting for verification')).toBeVisible();

	// The student ID is taken now, but the answer must not give that away.
	const stranger = await (await browser.newContext()).newPage();
	await open(stranger, '/register');
	for (const [label, value] of [['First name', 'Copy'], ['Surname', 'Cat'], ['Birthdate', '2003-01-01'], ['Phone number', '09175550001'], ['Student ID', digits], ['Email', `copy-${RUN}@ubuild.test`]] as const) await stranger.getByRole('textbox', { name: label }).fill(value);
	await stranger.getByLabel('Department').selectOption({ index: 1 });
	await stranger.getByLabel('Password', { exact: true }).fill(first);
	await stranger.getByLabel('Confirm password').fill(first);
	await stranger.getByRole('checkbox').check();
	await stranger.getByRole('button', { name: 'Create account' }).click();
	await expect(stranger.getByRole('heading', { name: 'Almost done' })).toBeVisible();

	const admin = await (await browser.newContext({ storageState: as('admin') })).newPage();
	await open(admin, `/admin/users?status=pending&q=${encodeURIComponent(surname)}`);
	await admin.getByRole('link', { name: `Nena ${surname}` }).click();
	await expect(admin.getByText(digits.replace(/^(..)(....)/, '$1-$2-'))).toBeVisible();
	await admin.waitForFunction(() => document.documentElement.dataset.ready === 'yes');
	await admin.getByRole('button', { name: 'Verify' }).click();
	await expect(admin.getByRole('button', { name: 'Verify' })).toHaveCount(0);
	await page.goto('/dashboard');
	await expect(page.getByText('waiting for verification')).toHaveCount(0);

	await open(stranger, '/forgot-password');
	await stranger.getByLabel('Email').fill(email);
	await stranger.getByRole('button', { name: 'Send link' }).click();
	await expect(stranger.getByRole('heading', { name: 'Check your email' })).toBeVisible();
	const reset = await link(request, email, 'recovery');
	await stranger.goto(reset);
	await expect(stranger).toHaveURL('/reset-password');
	await stranger.getByLabel('New password', { exact: true }).fill(second);
	await stranger.getByLabel('Confirm new password').fill(second);
	await stranger.getByRole('button', { name: 'Save password' }).click();
	await expect(stranger).toHaveURL('/dashboard');
	await stranger.context().clearCookies();
	await stranger.goto(reset);
	await expect(stranger.getByText('expired or was already used')).toBeVisible();
	await stranger.getByLabel('Email').fill(email);
	await stranger.getByLabel('Password').fill(first);
	await stranger.getByRole('button', { name: 'Sign in' }).click();
	await expect(stranger.getByText('The email or password is not right.')).toBeVisible();
	await stranger.getByLabel('Password').fill(second);
	await stranger.getByRole('button', { name: 'Sign in' }).click();
	await expect(stranger).toHaveURL('/dashboard');

	// Another device shows up by name, and stops working the moment it is signed out.
	await open(stranger, '/settings/account');
	const devices = stranger.getByRole('region', { name: 'Your devices' });
	await expect(devices.getByText('Chrome on Windows').first()).toBeVisible();
	await expect(devices.getByText('This device')).toHaveCount(1);
	await devices.getByRole('button', { name: 'Sign out all others' }).click();
	await stranger.getByRole('dialog').getByRole('button', { name: 'Sign out others' }).click();
	await expect(devices.getByRole('listitem')).toHaveCount(1);
	await page.goto('/dashboard');
	await expect(page).toHaveURL(/\/sign-in/);

	// Notifications are switches that save themselves.
	const reviews = stranger.getByRole('switch', { name: 'Reviews' });
	await reviews.click();
	await expect(reviews).toHaveAttribute('aria-checked', 'false');
	await open(stranger, '/settings/account');
	await expect(reviews).toHaveAttribute('aria-checked', 'false');
	await expect(stranger.getByRole('switch', { name: 'Your projects' })).toHaveAttribute('aria-checked', 'true');

	// Personal details are locked until Edit, and Cancel puts the saved ones back.
	await open(stranger, '/settings/identity');
	const surnameField = stranger.getByLabel('Surname');
	await expect(surnameField).toBeDisabled();
	await stranger.getByRole('button', { name: 'What happens when I change something?' }).hover();
	await expect(stranger.getByRole('tooltip')).toBeVisible();
	await stranger.keyboard.press('Escape');
	await expect(stranger.getByRole('tooltip')).toBeHidden();
	await stranger.getByRole('link', { name: 'Edit', exact: true }).click();
	await surnameField.fill('Wrong');
	await stranger.getByRole('link', { name: 'Cancel' }).click();
	await expect(surnameField).toBeDisabled();
	await expect(surnameField).toHaveValue(surname);
	await stranger.getByRole('link', { name: 'Edit', exact: true }).click();
	await stranger.getByRole('textbox', { name: 'Phone number' }).fill('12');
	await stranger.getByRole('button', { name: 'Save details' }).click();
	await expect(stranger.locator('#phone-error')).toBeVisible();
	await stranger.getByRole('textbox', { name: 'Phone number' }).fill('0917 555 0009');
	await stranger.getByRole('button', { name: 'Save details' }).click();
	await expect(surnameField).toBeDisabled();
	await expect(stranger.getByRole('textbox', { name: 'Phone number' })).toHaveValue(/9175550009/);
	await open(stranger, '/settings/account');

	// A code by email: proved once to switch it on, then asked for at every sign-in.
	await stranger.getByRole('button', { name: 'Turn on' }).click();
	const firstCode = await codeFor(request, email);
	await stranger.getByLabel('Code from the email').fill(firstCode === '000000' ? '111111' : '000000');
	await stranger.getByRole('button', { name: 'Confirm' }).click();
	await expect(stranger.getByText('not right or has expired')).toBeVisible();
	await stranger.getByLabel('Code from the email').fill(firstCode);
	await stranger.getByRole('button', { name: 'Confirm' }).click();
	await expect(stranger.getByRole('button', { name: 'Turn off' })).toBeVisible();

	// Changing the password signs everyone out, and signing in needs the code.
	const third = 'simple88';
	await stranger.getByRole('button', { name: 'Change password' }).click();
	const dialog = stranger.getByRole('dialog');
	await dialog.getByLabel('Current password').fill(first);
	await dialog.getByLabel('New password', { exact: true }).fill(third);
	await dialog.getByLabel('Confirm new password').fill(third);
	await dialog.getByRole('button', { name: 'Save password' }).click();
	await expect(dialog.getByText('This is not your current password.')).toBeVisible();
	await dialog.getByLabel('Current password').fill(second);
	await dialog.getByRole('button', { name: 'Save password' }).click();
	await expect(stranger.getByText('Your password was changed.')).toBeVisible();
	await stranger.getByLabel('Email').fill(email);
	await stranger.getByLabel('Password').fill(third);
	await stranger.getByRole('button', { name: 'Sign in' }).click();
	await expect(stranger).toHaveURL(/\/sign-in\/code/);
	await stranger.waitForFunction(() => document.documentElement.dataset.ready === 'yes');
	const unused = await codeFor(request, email, [firstCode]);
	// Asked again too soon: the page counts down, then sends a new code by itself.
	await stranger.goto(`${stranger.url()}&wait=3`);
	await expect(stranger.getByText(/New code in \ds/)).toBeVisible();
	await expect(stranger.getByText('We sent you a new code.')).toBeVisible();
	await expect(stranger.getByText(/New code in \d\ds/)).toBeVisible();
	const secondCode = await codeFor(request, email, [firstCode, unused]);
	// The password alone has not opened anything.
	await (async () => { const peek = await stranger.context().newPage(); await peek.goto('/dashboard'); await expect(peek).toHaveURL(/\/sign-in/); await peek.close(); })();
	await stranger.getByLabel('Code from the email').fill(secondCode);
	await stranger.getByRole('button', { name: 'Sign in' }).click();
	await expect(stranger).toHaveURL('/settings/account');
	await open(stranger, '/settings/account');
	await stranger.getByRole('button', { name: 'Turn off' }).click();
	await dialog.getByLabel('Current password').fill(third);
	await dialog.getByRole('button', { name: 'Turn off' }).click();
	await expect(stranger.getByRole('button', { name: 'Turn on' })).toBeVisible();

	await stranger.getByRole('button', { name: 'Request deletion' }).click();
	await stranger.getByRole('dialog').getByRole('button', { name: 'Request deletion' }).click();
	await expect(stranger.getByText('You asked for your account to be deleted.')).toBeVisible();
	await open(admin, admin.url());
	await admin.getByRole('button', { name: 'Delete account' }).click();
	await admin.getByRole('dialog').getByRole('button', { name: 'Delete account' }).click();
	await expect(admin).toHaveURL(/status=deletion/);
	await stranger.goto('/dashboard');
	await expect(stranger).toHaveURL(/\/sign-in/);
});

test('a new notification appears without reloading', async ({ browser }) => {
	const ben = await (await browser.newContext({ storageState: as('ben') })).newPage();
	await open(ben, '/');
	const bell = ben.getByRole('button', { name: /^Notifications/ });
	const unread = async () => Number(/(\d+) unread/.exec(await bell.innerText())?.[1] ?? 0);
	const before = await unread();
	await ben.waitForTimeout(3000); // the live channel joins in the background
	const dan = await (await browser.newContext({ storageState: as('dan') })).newPage();
	await open(dan, '/projects/hand-cranked-coconut-dehusker');
	const mine = dan.getByRole('region', { name: 'Ratings and reviews' });
	await expect(mine.getByRole('button', { name: '5 stars, Excellent' })).toBeVisible();
	// A review an earlier run left behind: only a new one tells the owner.
	if (await mine.getByRole('button', { name: 'Remove' }).count()) {
		await mine.getByRole('button', { name: 'Remove' }).click();
		await dan.getByRole('dialog').getByRole('button', { name: 'Remove' }).click();
		await expect(mine.getByRole('button', { name: 'Remove' })).toHaveCount(0);
	}
	await mine.getByRole('button', { name: '5 stars, Excellent' }).click();
	await mine.getByLabel('Your review').fill(`The bearings run quietly. ${RUN}`);
	await mine.getByRole('button', { name: 'Post review' }).click();
	await expect.poll(unread, { timeout: 10_000 }).toBeGreaterThan(before);
	await bell.press('Enter');
	const row = ben.getByRole('menu').getByRole('link', { name: /Dan Sample rated/ }).first();
	await expect(row).toBeVisible();
	await expect(row.getByText('DS', { exact: true })).toBeVisible(); // Dan's picture, or initials without one
	// The keyboard reaches the list: first "Mark all as read", then the newest.
	await ben.keyboard.press('Tab');
	await expect(ben.getByRole('button', { name: 'Mark all as read' })).toBeFocused();
	await ben.keyboard.press('Tab');
	await expect(row).toBeFocused();
	await ben.keyboard.press('Escape');
	await expect(ben.getByRole('menu')).toHaveCount(0);
});

test.describe('administration', () => {
	test.use({ storageState: as('admin') });
	test('a report leads to removal and lands in the audit log', async ({ page, browser }) => {
		const text = `Buy cheap followers ${RUN}`;
		const dan = await (await browser.newContext({ storageState: as('dan') })).newPage();
		await open(dan, '/discover');
		// A removed review cannot be written again, so every run needs a project Dan has not been removed from.
		const slug = await dan.evaluate(async (body) => {
			const { data } = await (await fetch('/api/projects')).json();
			for (const project of data) {
				if (project.slug === 'hand-cranked-coconut-dehusker') continue; // another test uses Dan's review there
				const sent = await fetch(`/api/projects/${project.id}/review`, { method: 'PUT', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ rating: 1, body }) });
				if (sent.ok) return project.slug as string;
			}
		}, text);
		await open(dan, `/projects/${slug}`);
		const written = dan.getByRole('region', { name: 'Ratings and reviews' }).getByRole('article').filter({ hasText: text });
		await expect(written.getByRole('img', { name: 'Rated 1.0 out of 5' })).toBeVisible();
		const ana = await (await browser.newContext({ storageState: as('ana') })).newPage();
		await open(ana, `/projects/${slug}`);
		await ana.getByRole('region', { name: 'Ratings and reviews' }).getByRole('article').filter({ hasText: text }).getByRole('button', { name: 'Report' }).click();
		await ana.getByLabel('Spam or advertising').check();
		await ana.getByRole('button', { name: 'Send report' }).click();
		await expect(ana.getByText('A moderator will look at this.')).toBeVisible();

		await open(page, '/admin/reports');
		const report = page.getByRole('listitem').filter({ hasText: text });
		await report.getByRole('button', { name: 'Remove content' }).click();
		await page.getByRole('button', { name: 'Take down' }).click();
		await expect(report).toHaveCount(0);
		await ana.reload();
		await expect(ana.getByText(text)).toHaveCount(0);
		await page.goto('/admin/audit?kind=review');
		await expect(page.getByText('Review removed').first()).toBeVisible();
	});
	test('categories can be added and hidden', async ({ page }) => {
		await open(page, '/admin/taxonomy/categories');
		await page.getByRole('button', { name: 'Add category' }).click();
		await page.getByLabel('Name', { exact: true }).fill(`Test ${RUN}`);
		await page.getByRole('button', { name: 'Save' }).click();
		await page.getByRole('button', { name: `Edit Test ${RUN}` }).click();
		await page.getByLabel('Can be chosen for new projects').uncheck();
		await page.getByRole('button', { name: 'Save' }).click();
		await expect(page.getByRole('row', { name: new RegExp(`Test ${RUN}`) }).getByText('Hidden')).toBeVisible();
	});
});

test('a username can be changed, but not to a reserved one', async ({ browser }) => {
	const page = await (await browser.newContext({ storageState: as('dan') })).newPage();
	const mine = `dan-${RUN}`;
	await open(page, '/settings');
	const username = page.getByRole('textbox', { name: 'Username' });
	const section = page.getByRole('region', { name: 'Picture and username' });
	await expect(username).toBeDisabled();
	await section.getByRole('link', { name: 'Edit' }).click();
	await username.fill('ub-admin');
	await section.getByRole('button', { name: 'Save' }).click();
	await expect(page.getByText('This username is reserved. Try another one.')).toBeVisible();
	await username.fill(mine);
	await section.getByRole('button', { name: 'Save' }).click();
	await expect(page.getByText('Username changed.')).toBeVisible();
	await expect(username).toBeDisabled();
	// Your name in the account menu leads to the public profile.
	await page.getByRole('button', { name: 'Your account' }).click();
	await page.getByRole('menuitem', { name: /See your public profile/ }).click();
	await expect(page).toHaveURL(`/u/${mine}`);
	const card = page.getByRole('article').first();
	await expect(card.getByText(`@${mine}`, { exact: true })).toBeVisible();
	await expect(card.getByRole('listitem').filter({ hasText: /^(Student|Alumni)$/ })).toBeVisible();
	await page.context().close();
});

test('an administrator gives and takes back the Founder badge', async ({ browser }) => {
	const page = await (await browser.newContext({ storageState: as('admin') })).newPage();
	await open(page, '/admin/users?q=Cara+Sample');
	await page.getByRole('main').getByRole('link', { name: 'Cara Sample' }).first().click();
	await page.getByRole('button', { name: 'Give Founder badge' }).click();
	await expect(page.getByRole('button', { name: 'Remove Founder badge' })).toBeVisible();
	const visitor = await (await browser.newContext()).newPage();
	await open(visitor, '/people?q=cara+sample');
	await expect(visitor.getByRole('list', { name: 'Badges' }).first().getByText('Founder')).toBeVisible();
	await page.getByRole('button', { name: 'Remove Founder badge' }).click();
	await expect(page.getByRole('button', { name: 'Give Founder badge' })).toBeVisible();
	await page.context().close();
	await visitor.context().close();
});

test('social accounts are linked one by one and keep what is typed elsewhere', async ({ browser }) => {
	const page = await (await browser.newContext({ storageState: as('dan') })).newPage();
	await open(page, '/settings');
	const row = page.getByRole('region', { name: 'Social accounts' }).getByRole('listitem').filter({ hasText: 'TikTok' });
	await page.getByLabel('About you').fill('Not saved yet');
	await row.getByRole('link', { name: 'Link' }).click();
	await row.getByRole('textbox').fill('https://example.com/dan');
	await row.getByRole('button', { name: 'Save' }).click();
	await expect(row.getByText('Enter your username, or paste the link to your profile on this site.')).toBeVisible();
	await row.getByRole('textbox').fill(`@dan.${RUN}`);
	await row.getByRole('button', { name: 'Save' }).click();
	await expect(row.getByRole('link', { name: `tiktok.com/@dan.${RUN}` })).toBeVisible();
	await expect(page.getByLabel('About you')).toHaveValue('Not saved yet');
	await page.getByRole('link', { name: 'your profile page' }).click();
	await expect(page).toHaveURL(/\/u\//);
	await expect(page.getByRole('link', { name: 'TikTok', exact: true })).toHaveAttribute('href', `https://tiktok.com/@dan.${RUN}`);
	await open(page, '/settings');
	await row.getByRole('button', { name: 'Remove' }).click();
	await expect(row.getByText('Not linked')).toBeVisible();
	await page.context().close();
});

test('the virtual ID turns over and its QR code leads to the profile', async ({ browser }) => {
	const page = await (await browser.newContext({ storageState: as('ana') })).newPage();
	await open(page, '/dashboard/id');
	await expect(page.getByRole('region', { name: 'Front of the ID' })).toContainText(/UBD-\d{2}-\d{4}-\d{3}/);
	await page.getByRole('button', { name: 'Show the back' }).click();
	const qr = page.getByRole('img', { name: 'QR code that opens the public profile' });
	await expect(qr).toBeVisible();
	const link = await page.evaluate(async () => {
		const { card } = await fetch('/dashboard/id/__data.json').then(async (r) => ({ card: await r.text() }));
		return /"([0-9a-f]{12})"/.exec(card)![1];
	});
	const stranger = await (await browser.newContext()).newPage();
	await stranger.goto(`/id/${link}`);
	await expect(stranger.getByRole('heading', { level: 1, name: 'Ana Sample' })).toBeVisible();
	await page.context().close();
	await stranger.context().close();
});

test('a printed card is requested, downloaded as a PDF and handed over', async ({ browser }) => {
	const member = await (await browser.newContext({ storageState: as('dan') })).newPage();
	const admin = await (await browser.newContext({ storageState: as('admin') })).newPage();
	await open(member, '/dashboard/id');
	await member.getByRole('button', { name: 'Request a PVC card' }).click();
	const ask = member.getByRole('dialog');
	await expect(ask).toContainText('₱100');
	await ask.getByRole('button', { name: 'Request for ₱100' }).click();
	await expect(member.getByRole('heading', { name: 'Your printed card is on its way' })).toBeVisible();

	await open(admin, '/dashboard/notifications');
	await admin.getByRole('main').getByRole('link', { name: /Dan Sample requested a printed card/ }).first().click();
	const request = admin.getByRole('listitem').filter({ has: admin.getByRole('link', { name: 'Dan Sample' }) });
	const waiting = admin.waitForEvent('download');
	await request.getByRole('button', { name: 'Download PDF' }).click();
	const file = await waiting;
	expect(file.suggestedFilename()).toMatch(/^ubuild-id-[\w-]+\.pdf$/);
	const pdf = (await readFile(await file.path())).toString('latin1');
	expect(pdf.startsWith('%PDF-1.4')).toBe(true);
	// 85.6 by 53.98 millimetres in points, twice: the front and the back.
	expect(pdf.match(/MediaBox\[0 0 242\.646 153\.014\]/g)).toHaveLength(2);

	await request.getByRole('button', { name: 'Mark as ready' }).click();
	await expect(request).toHaveCount(0);
	await member.reload();
	await expect(member.getByRole('heading', { name: 'Your printed card is ready' })).toBeVisible();
	await open(admin, '/admin/cards?status=ready');
	await request.getByRole('button', { name: 'Paid and handed over' }).click();
	await expect(request).toHaveCount(0);
	await member.context().close();
	await admin.context().close();
});

test('an administrator dresses up the site for everyone', async ({ browser }) => {
	const admin = await (await browser.newContext({ storageState: as('admin') })).newPage();
	const visitor = await (await browser.newContext()).newPage();
	const html = (page: Page) => page.locator('html');
	try {
		await open(admin, '/admin/themes');
		// When saving fails, the look that was there comes back.
		await admin.route('**/admin/themes*', (route) => (route.request().method() === 'POST' ? route.abort() : route.continue()));
		await admin.getByRole('button', { name: 'Use Christmas' }).click();
		await expect(admin.getByText('The theme could not be changed')).toBeVisible();
		await expect(html(admin)).toHaveAttribute('data-season', 'none');
		await admin.unroute('**/admin/themes*');
		// The new look is there while it is still being saved.
		await admin.route('**/admin/themes*', async (route) => {
			if (route.request().method() === 'POST') await new Promise((done) => setTimeout(done, 1500));
			await route.continue();
		});
		await admin.getByRole('button', { name: 'Use Christmas' }).click();
		await expect(admin.getByText('Saving')).toBeVisible();
		await expect(html(admin)).toHaveAttribute('data-season', 'christmas');
		await expect(admin.getByText('Christmas is on for everyone.')).toBeVisible();
		await admin.unroute('**/admin/themes*');
		await open(visitor, '/');
		await expect(html(visitor)).toHaveAttribute('data-season', 'christmas');
		await expect(visitor.locator('.sky span').first()).toBeAttached();
		await visitor.getByRole('button', { name: 'Stop falling decorations' }).click();
		await expect(visitor.locator('.sky')).toHaveCount(0);
		await visitor.emulateMedia({ reducedMotion: 'reduce' });
		await visitor.evaluate(() => localStorage.removeItem('still'));
		await open(visitor, '/');
		await visitor.waitForTimeout(2000);
		await expect(visitor.locator('.sky')).toHaveCount(0);
	} finally {
		await admin.unroute('**/admin/themes*');
		await open(admin, '/admin/themes');
		// Missing when the test failed before it changed anything; waiting for it would hide that failure.
		const back = admin.getByRole('button', { name: 'Use UBuild' });
		if (await back.isVisible()) await back.click();
		await expect(html(admin)).toHaveAttribute('data-season', 'none');
		await expect(admin.getByText('In use')).toBeVisible();
	}
	await admin.context().close();
	await visitor.context().close();
});
