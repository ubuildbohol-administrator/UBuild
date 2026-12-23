import { expect, test } from '@playwright/test';
import { as, open, RUN } from './helpers.ts';

test.describe('a verified member', () => {
	test.use({ storageState: as('cara') });

	test('claims the badge of the first 20 builders and is welcomed', async ({ page }) => {
		await open(page, '/settings/badge');
		const claim = page.getByRole('button', { name: 'Claim the badge' });
		// Claimed for good, so only the first run on a database can press it.
		if (await claim.count()) {
			await claim.click();
			const welcome = page.getByRole('dialog', { name: 'Welcome to the first 20' });
			await welcome.getByRole('link', { name: 'See your profile' }).click();
			await expect(page).toHaveURL(/\/u\//);
		} else await expect(page.getByRole('heading', { level: 1 })).toHaveText('The badge is yours');
		await open(page, '/projects/bamboo-covered-court');
		await expect(page.getByRole('complementary').getByRole('img', { name: 'Verified, one of the first 20 builders' }).first()).toBeVisible();
	});

	test('votes once, takes it back and votes again', async ({ page }) => {
		await open(page, '/projects/hand-cranked-coconut-dehusker');
		const button = page.getByRole('complementary').getByRole('button', { name: /Upvote/ });
		const total = async () => Number(/(\d+) votes? in total/.exec(await page.getByRole('complementary').innerText())![1]);
		if ((await button.getAttribute('aria-pressed')) === 'true') {
			const withdrawn = page.waitForResponse((r) => r.url().endsWith('/vote') && r.ok());
			await button.click();
			await withdrawn;
			await open(page, page.url());
		}
		const before = await total();
		for (const [pressed, votes] of [['true', before + 1], ['false', before], ['true', before + 1]] as const) {
			const saved = page.waitForResponse((r) => r.url().endsWith('/vote') && r.ok());
			await button.click();
			await saved;
			await expect(button).toHaveAttribute('aria-pressed', pressed);
			expect(await total()).toBe(votes);
		}
		await page.reload();
		await expect(button).toHaveAttribute('aria-pressed', 'true');
		expect(await total()).toBe(before + 1);
	});

	test('cannot vote for or review their own project', async ({ page }) => {
		await open(page, '/projects/bamboo-covered-court');
		await expect(page.getByRole('complementary').getByRole('button', { name: /Upvote/ })).toBeDisabled();
		await expect(page.getByLabel('Your review')).toHaveCount(0);
		// Going around the page does not help.
		const id = await page.evaluate(async () => (await (await fetch('/api/me/projects')).json()).data[0].id);
		const status = await page.evaluate(async (project) => (await fetch(`/api/projects/${project}/vote`, { method: 'PUT' })).status, id);
		expect(status).toBe(403);
	});

	test('gives stars, writes a review, changes it and can take it back', async ({ page }) => {
		await open(page, '/projects/jeepney-route-finder');
		const section = page.getByRole('region', { name: 'Ratings and reviews' });
		const stars = (label: string) => section.getByRole('button', { name: label });
		const remove = section.getByRole('button', { name: 'Remove' });
		// Starting without a rating, whatever an earlier run left behind.
		await expect(stars('5 stars, Excellent')).toBeVisible();
		if (await remove.count()) {
			await remove.click();
			await page.getByRole('dialog').getByRole('button', { name: 'Remove' }).click();
			await expect(remove).toHaveCount(0);
		}
		// The box grows with the text and cannot be dragged.
		const box = page.getByLabel('Your review');
		const height = () => box.evaluate((el) => el.clientHeight);
		const small = await height();
		await box.fill('A line.\n'.repeat(12));
		expect(await height()).toBeGreaterThan(small * 2);
		await expect(box).toHaveCSS('resize', 'none');
		// The stars beside the vote button save at once and keep what is being typed below.
		const text = `Found my route in seconds. ${RUN}`;
		await page.getByLabel('Your review').fill(text);
		await page.getByRole('complementary').getByRole('button', { name: '5 stars, Excellent' }).click();
		await expect(page.getByText('Your rating was saved.')).toBeVisible();
		await expect(stars('5 stars, Excellent')).toHaveAttribute('aria-pressed', 'true');
		await expect(page.getByLabel('Your review')).toHaveValue(text);

		await stars('4 stars, Very good').click();
		await section.getByRole('button', { name: 'Post review' }).click();
		const written = section.getByRole('article').filter({ hasText: text });
		await expect(written).toHaveCount(1);
		await expect(written.getByRole('img', { name: 'Rated 4.0 out of 5' })).toBeVisible();
		await section.getByRole('button', { name: 'Edit' }).click();
		await stars('3 stars, Good').click();
		await section.getByRole('button', { name: 'Save review' }).click();
		await expect(written.getByRole('img', { name: 'Rated 3.0 out of 5' })).toBeVisible();

		const sure = page.getByRole('dialog', { name: 'Remove your rating?' });
		await remove.click();
		await sure.getByRole('button', { name: 'Cancel' }).click();
		await expect(sure).toHaveCount(0);
		await expect(written).toHaveCount(1);
		await page.reload();
		await expect(written).toHaveCount(1);

		await open(page, '/leaderboard?period=rated');
		await expect(page.getByRole('link', { name: 'Top rated' })).toHaveAttribute('aria-current', 'page');
		await expect(page.getByRole('main').getByText(/\d+ ratings?$/).first()).toBeVisible();
	});

	test('cannot open the administration or other drafts', async ({ page }) => {
		expect((await page.goto('/admin'))?.status()).toBe(403);
		expect((await page.goto('/admin/users'))?.status()).toBe(403);
		expect((await page.goto('/dashboard/projects/00000000-0000-4000-8000-000000000000'))?.status()).toBe(404);
	});

	test('a request from another site changes nothing', async ({ page }) => {
		await page.goto('/');
		const response = await page.request.put('/api/me/notification-mutes', { data: [], headers: { origin: 'https://evil.test' } });
		expect(response.status()).toBe(403);
	});
});

test.describe('someone not verified yet', () => {
	test.use({ storageState: as('pending') });
	test('can browse and prepare drafts, but not take part', async ({ page }) => {
		await open(page, '/projects/jeepney-route-finder');
		await expect(page.getByText('waiting for verification')).toBeVisible();
		await expect(page.getByRole('complementary').getByRole('button', { name: /Upvote/ })).toBeDisabled();
		await expect(page.getByLabel('Your review')).toHaveCount(0);
		await open(page, '/submit');
		await page.getByLabel('Project title').fill(`Pending draft ${RUN}`);
		await page.getByRole('button', { name: 'Start draft' }).click();
		await expect(page.getByRole('heading', { level: 1 })).toHaveText(`Pending draft ${RUN}`);
		// Unsaved changes ask before leaving, and staying keeps them.
		const back = page.getByRole('main').getByRole('link', { name: 'My projects', exact: true }).last();
		const leave = page.getByRole('dialog', { name: 'Leave without saving?' });
		await page.getByLabel('Short description').fill('Half a thought');
		await back.click();
		await leave.getByRole('button', { name: 'Keep editing' }).click();
		await expect(page.getByLabel('Short description')).toHaveValue('Half a thought');
		await back.click();
		await leave.getByRole('button', { name: 'Leave' }).click();
		await expect(page).toHaveURL('/dashboard/projects');
		await page.getByRole('main').getByRole('link', { name: `Pending draft ${RUN}` }).first().click();
		await page.getByRole('button', { name: 'Check and submit' }).click();
		await expect(page.getByRole('button', { name: 'Submit for review' })).toBeDisabled();
		await page.getByRole('button', { name: 'Delete draft' }).click();
		await page.getByRole('dialog').getByRole('button', { name: 'Delete draft' }).click();
		await expect(page).toHaveURL('/dashboard/projects');
	});
	test('is invited to the free badge and told what it takes', async ({ page }) => {
		await open(page, '/dashboard/notifications');
		await page.getByRole('main').getByRole('link', { name: /Publish one project to claim a free verified badge/ }).click();
		await expect(page).toHaveURL('/settings/badge');
		await expect(page.getByRole('heading', { level: 1 })).toHaveText('Publish a project, claim this badge');
		await expect(page.getByRole('button', { name: 'Claim the badge' })).toHaveCount(0);
		await expect(page.getByRole('main').getByRole('link', { name: 'Submit a project' })).toBeVisible();
	});
});
