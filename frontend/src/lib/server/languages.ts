import { GITHUB_TOKEN } from '$app/env/private';
import type { Language } from '#lib/types.ts';
// Every colour GitHub gives a language, from github-linguist/linguist, lib/linguist/languages.yml (MIT).
import colors from './language-colors.json' with { type: 'json' };

const FRESH = 60 * 60_000;
/** shortcut: remembered per server process and never emptied, one small entry per linked repository; move to the API's database if that outgrows memory. */
const known = new Map<string, { languages: Language[]; at: number }>();

/** "owner/name" of a link to a GitHub repository or to anything inside it, else null. */
export function repository(link: string | null | undefined) {
	const url = URL.parse(link ?? '');
	if (!url || !/^(www\.)?github\.com$/.test(url.hostname)) return null;
	const [, owner = '', name = ''] = url.pathname.split('/');
	const repo = `${owner}/${name.replace(/\.git$/, '')}`;
	return /^[\w-]+\/[\w.-]+$/.test(repo) ? repo : null;
}

/** GitHub counts bytes of code per language; this turns them into shares of the whole, largest first. */
export function shares(bytes: Record<string, number>): Language[] {
	const total = Object.values(bytes).reduce((sum, n) => sum + n, 0);
	return Object.entries(bytes)
		.filter(([, n]) => n > 0)
		.sort(([, a], [, b]) => b - a)
		.map(([name, n]) => ({ name, percent: (n / total) * 100, color: (colors as Record<string, string>)[name] ?? '#8b949e' }));
}

/** The languages of a public repository, empty when it is private or gone. Null when GitHub gave no answer and none is remembered. */
export async function languages(repo: string): Promise<Language[] | null> {
	const entry = known.get(repo);
	if (entry && Date.now() - entry.at < FRESH) return entry.languages;
	try {
		const response = await fetch(`https://api.github.com/repos/${repo}/languages`, {
			headers: { accept: 'application/vnd.github+json', 'user-agent': 'ubuild-website', ...(GITHUB_TOKEN && { authorization: `Bearer ${GITHUB_TOKEN}` }) },
			signal: AbortSignal.timeout(5000)
		});
		if (!response.ok && response.status !== 404) throw new Error(`status ${response.status}`);
		const found = response.ok ? shares(await response.json()) : [];
		known.set(repo, { languages: found, at: Date.now() });
		return found;
	} catch (cause) {
		console.error('GitHub languages failed', cause instanceof Error ? cause.message : cause);
		return entry?.languages ?? null;
	}
}
