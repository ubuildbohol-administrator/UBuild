import { list } from '#lib/server/api.ts';
import type { PostCard, ProjectCard } from '#lib/types.ts';
import type { RequestHandler } from './$types';

// shortcut: lists the newest 480 projects and 13 posts, enough for years of one university; page the sitemap beyond that.
export const GET: RequestHandler = async (event) => {
	const first = await list<ProjectCard[]>(event, '/projects', { anonymous: true });
	const pages = Math.min(20, Math.ceil(first.meta.total / first.meta.per_page));
	const projects = [...first.data];
	for (let page = 2; page <= pages; page++) projects.push(...(await list<ProjectCard[]>(event, `/projects?page=${page}`, { anonymous: true })).data);
	const posts = (await list<PostCard[]>(event, '/posts', { anonymous: true })).data;
	const paths = ['/', '/discover', '/spotlight', '/leaderboard', '/leaderboard/archive', '/departments', '/tags', '/people', '/blog', '/rules', '/privacy', ...posts.map((p) => `/blog/${p.slug}`), ...projects.map((p) => `/projects/${p.slug}`)];
	const body = `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">${paths.map((p) => `<url><loc>${event.url.origin}${p}</loc></url>`).join('')}</urlset>`;
	return new Response(body, { headers: { 'content-type': 'application/xml', 'cache-control': 'public, max-age=3600' } });
};
