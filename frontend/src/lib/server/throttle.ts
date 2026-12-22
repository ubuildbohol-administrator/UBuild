const WINDOW = 10 * 60_000;
const attempts = new Map<string, { count: number; until: number }>();

/**
 * Slows down password guessing for one address and one account.
 * shortcut: counted per server process, on top of Supabase's own limits; move to the API's database if sign-in runs on many instances.
 */
export function tooMany(key: string, limit = 10, now = Date.now()) {
	if (attempts.size > 10_000) for (const [k, v] of attempts) if (v.until <= now) attempts.delete(k);
	const entry = attempts.get(key);
	if (!entry || entry.until <= now) {
		attempts.set(key, { count: 1, until: now + WINDOW });
		return false;
	}
	return ++entry.count > limit;
}

/** Signing in proves who it is, so earlier typing mistakes no longer count. */
export const forgive = (key: string) => void attempts.delete(key);
