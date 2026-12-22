import { defineConfig, devices } from '@playwright/test';

// Needs the local stack from the README (database seeded, API on 8080).
const baseURL = process.env.E2E_URL ?? 'http://localhost:5180';
export default defineConfig({
	testDir: 'e2e',
	outputDir: 'test-results',
	fullyParallel: false,
	workers: Number(process.env.E2E_WORKERS ?? 2),
	retries: process.env.CI ? 1 : 0,
	timeout: 60_000,
	reporter: process.env.CI ? [['github'], ['html', { open: 'never' }]] : 'list',
	use: { baseURL, channel: 'chrome', trace: 'retain-on-failure', screenshot: 'only-on-failure', timezoneId: 'Asia/Manila' },
	projects: [
		{ name: 'setup', testMatch: 'setup.ts' },
		{ name: 'desktop', testMatch: '*.spec.ts', testIgnore: 'mobile.spec.ts', use: { ...devices['Desktop Chrome'], channel: 'chrome' }, dependencies: ['setup'] },
		{ name: 'mobile', testMatch: 'mobile.spec.ts', use: { ...devices['Pixel 7'], channel: 'chrome' }, dependencies: ['setup'] }
	],
	webServer: process.env.E2E_URL ? undefined : { command: 'npm run dev', url: baseURL, reuseExistingServer: true, timeout: 60_000 }
});
