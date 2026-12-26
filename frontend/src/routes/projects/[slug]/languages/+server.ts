import { json } from '@sveltejs/kit';
import { get } from '#lib/server/api.ts';
import { languages, repository } from '#lib/server/languages.ts';
import type { ProjectDetail } from '#lib/types.ts';
import type { RequestHandler } from './$types';

// Asked by project, not by repository, so nobody can use this server to query GitHub at will.
export const GET: RequestHandler = async (event) => {
	const project = await get<ProjectDetail>(event, `/projects/${encodeURIComponent(event.params.slug)}`, { anonymous: true });
	const repo = repository(project.links.github_url);
	// Never kept: the page only asks once a link exists, and an old "none" would hide the languages of a link just added.
	if (!repo) return json([], { headers: { 'cache-control': 'no-store' } });
	const found = await languages(repo);
	// s-maxage lets the host's network answer for everyone, which keeps GitHub's hourly limit out of reach.
	return json(found ?? [], { headers: { 'cache-control': found ? 'public, max-age=300, s-maxage=3600, stale-while-revalidate=86400' : 'no-store' } });
};
