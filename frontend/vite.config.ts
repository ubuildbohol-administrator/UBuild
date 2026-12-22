import adapterNode from '@sveltejs/adapter-node';
import adapterVercel from '@sveltejs/adapter-vercel';
import { sveltekit } from '@sveltejs/kit/vite';
import tailwindcss from '@tailwindcss/vite';
import { svelteTesting } from '@testing-library/svelte/vite';
import { defineConfig } from 'vitest/config';

export default defineConfig({
	plugins: [
		tailwindcss(),
		sveltekit({
			adapter: process.env.VERCEL ? adapterVercel({ runtime: 'nodejs22.x' }) : adapterNode(),
			// Addresses that depend on the deployment (API, Supabase) are added in hooks.server.ts.
			csp: {
				mode: 'nonce',
				directives: {
					'default-src': ['self'],
					'script-src': ['self'],
					'style-src': ['self', 'unsafe-inline'],
					'img-src': ['self', 'data:', 'blob:', 'https:', 'http:'],
					'font-src': ['self'],
					'connect-src': ['self', 'https:', 'http:', 'ws:', 'wss:'],
					'frame-src': ['https://www.youtube-nocookie.com'],
					'object-src': ['none'],
					'base-uri': ['self'],
					'form-action': ['self'],
					'frame-ancestors': ['none']
				}
			}
		}),
		svelteTesting()
	],
	server: { port: 5180, strictPort: true },
	test: { include: ['src/**/*.test.ts'], environment: 'jsdom' }
});
