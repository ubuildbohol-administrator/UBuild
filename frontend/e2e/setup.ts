import { expect, test } from '@playwright/test';
import { as, PASSWORD, PEOPLE } from './helpers.ts';

for (const who of PEOPLE) {
	test(`sign in as ${who}`, async ({ page }) => {
		await page.goto('/sign-in');
		await page.getByLabel('Email').fill(`${who}@ubuild.test`);
		await page.getByLabel('Password').fill(PASSWORD);
		await page.getByRole('button', { name: 'Sign in' }).click();
		await expect(page).toHaveURL('/dashboard');
		await page.context().storageState({ path: as(who) });
	});
}
