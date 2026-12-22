import { readFileSync } from 'node:fs';
import type { Page } from '@playwright/test';

/** The development accounts all share the password written in the seed file's header. */
export const PASSWORD = /Password for all accounts: (\S+)/.exec(readFileSync(new URL('../../supabase/seed.sql', import.meta.url), 'utf8'))![1]!;
export const PEOPLE = ['admin', 'moderator', 'ana', 'ben', 'cara', 'dan', 'pending'] as const;
export const as = (who: (typeof PEOPLE)[number]) => `.auth/${who}.json`;

/** Svelte is ready once the page has hydrated; clicks before that use the plain HTML fallback. */
export async function open(page: Page, path: string) {
	await page.goto(path);
	await page.waitForFunction(() => document.documentElement.dataset.ready === 'yes');
}
/** Unique per run, so the tests can be repeated without resetting the database. */
export const RUN = Date.now().toString(36);
