import { expect, test } from '@playwright/test';
import { as, open, RUN } from './helpers.ts';

test('an administrator writes, publishes and deletes a post', async ({ browser }) => {
	const title = `Notes for next year ${RUN}`;
	const page = await (await browser.newContext({ storageState: as('admin') })).newPage();
	const visitor = await (await browser.newContext()).newPage();
	await open(page, '/admin/blog');
	await page.getByLabel('Title of a new post').fill(title);
	await page.getByRole('button', { name: 'Start draft' }).click();
	await expect(page).toHaveURL(/\/admin\/blog\/[0-9a-f-]{36}/);
	await open(page, page.url());

	await page.getByRole('button', { name: 'Publish' }).click();
	await expect(page.locator('#excerpt-error')).toBeVisible();
	await page.getByLabel('Summary').fill('What we would tell ourselves on the first day.');
	await page.getByLabel('Text').fill('## Start early\n\n<script>alert(1)</script>Ask for help **often**.');
	await page.getByRole('button', { name: 'Publish' }).click();
	const link = page.getByRole('link', { name: 'View post' });
	await expect(link).toBeVisible();

	const address = (await link.getAttribute('href'))!;
	await open(visitor, address);
	await expect(visitor.getByRole('heading', { name: 'Start early' })).toBeVisible();
	expect(await visitor.locator('.prose script').count()).toBe(0);

	await page.getByRole('button', { name: 'Delete post' }).click();
	await page.getByRole('dialog').getByRole('button', { name: 'Delete post' }).click();
	await expect(page).toHaveURL('/admin/blog');
	expect((await visitor.goto(address))!.status()).toBe(404);
});

test('members cannot open the blog administration', async ({ browser }) => {
	const page = await (await browser.newContext({ storageState: as('ana') })).newPage();
	expect((await page.goto('/admin/blog'))!.status()).toBe(403);
});
