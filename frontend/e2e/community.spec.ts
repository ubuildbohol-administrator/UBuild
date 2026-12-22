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
		page.once('dialog', (d) => d.accept());
		await comment.getByRole('button', { name: 'More for this comment' }).first().click();
		await page.getByRole('menuitem', { name: 'Delete' }).click();
		// The reply keeps its place under the removed comment.
		await expect(page.getByText(text, { exact: false })).toHaveCount(0);
		await expect(page.getByText(`Answering myself ${RUN}`)).toBeVisible();
		await page.reload();
		await expect(page.getByText(`Answering myself ${RUN}`)).toBeVisible();
	});

	test('reviews once and can change it', async ({ page }) => {
		await open(page, '/projects/jeepney-route-finder');
		await page.getByRole('button', { name: /Write a review|Edit your review/ }).click();
		await page.getByText('4 stars, Very good').click({ force: true });
		await page.getByLabel('Your review').fill(`Found my route in seconds. ${RUN}`);
		await page.getByRole('button', { name: /Publish review|Save review/ }).click();
		await expect(page.getByText(`Found my route in seconds. ${RUN}`)).toHaveCount(1);
		await expect(page.getByRole('button', { name: 'Edit your review' })).toBeVisible();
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
		await page.getByRole('button', { name: 'Check and submit' }).click();
		await expect(page.getByRole('button', { name: 'Submit for review' })).toBeDisabled();
		await page.getByRole('button', { name: 'Delete draft' }).click();
		await page.getByRole('dialog').getByRole('button', { name: 'Delete draft' }).click();
		await expect(page).toHaveURL('/dashboard/projects');
	});
});
