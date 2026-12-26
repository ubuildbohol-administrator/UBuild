import { defineEnvVars } from '@sveltejs/kit/env';

export const variables = defineEnvVars({
	/** Where this server reaches the Rust API. */
	API_URL: {},
	/** Proves to the API that forwarded client addresses come from this server. Same value on both sides. */
	PROXY_SECRET: {},
	/** Where this server reaches Supabase; differs from the public URL only inside Docker. */
	SUPABASE_URL: {},
	/** Optional. Raises GitHub's limit for reading project languages from 60 to 5,000 an hour. Give the token no permissions. */
	GITHUB_TOKEN: { schema: (value) => value || undefined },
	/** Where browsers reach the Rust API (images and uploads). */
	PUBLIC_API_URL: { public: true },
	/** Where browsers reach Supabase (live notifications). */
	PUBLIC_SUPABASE_URL: { public: true },
	/** The publishable key. Never the secret key. */
	PUBLIC_SUPABASE_PUBLISHABLE_KEY: { public: true }
});
