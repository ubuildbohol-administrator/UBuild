import { expect, test } from '@playwright/test';
import { as, open, RUN } from './helpers.ts';

test.describe('a verified member', () => {
	test.use({ storageState: as('cara') });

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
		await expect(page.getByRole('button', { name: 'Write a review' })).toHaveCount(0);
		// Going around the page does not help.
		const id = await page.evaluate(async () => (await (await fetch('/api/me/projects')).json()).data[0].id);
		const status = await page.evaluate(async (project) => (await fetch(`/api/projects/${project}/vote`, { method: 'PUT' })).status, id);
		expect(status).toBe(403);
	});

	test('comments, edits, replies and deletes', async ({ page }) => {
		await open(page, '/projects/jeepney-route-finder');
		const text = `How often are routes updated? ${RUN}`;
		await page.getByLabel('Add a comment').fill(text);
		await page.getByRole('button', { name: 'Comment', exact: true }).click();
		const comment = page.locator('li[id^="comment-"]', { hasText: text }).first();
		await expect(comment).toBeVisible();
		await comment.getByRole('button', { name: 'More for this comment' }).click();
		await page.getByRole('menuitem', { name: 'Edit' }).click();
		await page.getByLabel('Edit your comment').fill(`${text} (weekly?)`);
		await page.getByRole('button', { name: 'Save' }).click();
		await expect(comment.getByText('(edited)')).toBeVisible();
		await comment.getByRole('button', { name: 'Reply' }).click();
		await page.getByLabel('Your reply').fill(`Answering myself ${RUN}`);
		await comment.getByRole('button', { name: 'Reply', exact: true }).last().click();
		await expect(comment.getByText(`Answering myself ${RUN}`)).toBeVisible();
		await comment.getByRole('button', { name: 'More for this comment' }).first().click();
		await page.getByRole('menuitem', { name: 'Delete' }).click();
		const sure = page.getByRole('dialog', { name: 'Delete this comment?' });
		await sure.getByRole('button', { name: 'Cancel' }).click();
		await expect(sure).toHaveCount(0);
		await expect(comment.getByText('(edited)')).toBeVisible();
		await comment.getByRole('button', { name: 'More for this comment' }).first().click();
		await page.getByRole('menuitem', { name: 'Delete' }).click();
		await sure.getByRole('button', { name: 'Delete' }).click();
		// The reply keeps its place under the removed comment.
		await expect(page.getByText(text, { exact: false })).toHaveCount(0);
		await expect(page.getByText(`Answering myself ${RUN}`)).toBeVisible();
		await page.reload();
		await expect(page.getByText(`Answering myself ${RUN}`)).toBeVisible();
	});

	test('gives stars with one tap, adds a review and can change both', async ({ page }) => {
		await open(page, '/projects/jeepney-route-finder');
		const section = page.getByRole('region', { name: 'Reviews' });
		const stars = (label: string) => section.getByRole('button', { name: label });
		// Starting without a rating, whatever an earlier run left behind.
		await expect(stars('5 stars, Excellent')).toBeVisible();
		if (await section.getByRole('button', { name: 'Remove' }).count()) {
			await section.getByRole('button', { name: 'Remove' }).click();
			await page.getByRole('dialog').getByRole('button', { name: 'Remove' }).click();
			await expect(section.getByRole('heading', { name: 'Rate this project' })).toBeVisible();
		}
		// The stars beside the vote button and the ones further down are the same rating.
		await page.getByRole('complementary').getByRole('button', { name: '5 stars, Excellent' }).click();
		await expect(page.getByText('Your rating was saved.')).toBeVisible();
		await expect(section.getByRole('heading', { name: 'Your rating' })).toBeVisible();
		await page.reload();
		await expect(stars('5 stars, Excellent')).toHaveAttribute('aria-pressed', 'true');
		await page.waitForFunction(() => document.documentElement.dataset.ready === 'yes');

		await section.getByRole('button', { name: 'Write a review' }).click();
		await page.getByLabel('Your review').fill(`Found my route in seconds. ${RUN}`);
		// Changing the stars while writing keeps the text.
		await stars('4 stars, Very good').click();
		await section.getByRole('button', { name: 'Publish review' }).click();
		await expect(section.getByText(`Found my route in seconds. ${RUN}`)).toHaveCount(1);
		await expect(stars('4 stars, Very good')).toHaveAttribute('aria-pressed', 'true');
		await expect(section.getByRole('button', { name: 'Edit your review' })).toBeVisible();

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
		await expect(page.getByLabel('Add a comment')).toHaveCount(0);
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
});
