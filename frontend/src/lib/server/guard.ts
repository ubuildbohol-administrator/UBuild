import { error, redirect, type RequestEvent } from '@sveltejs/kit';

/** Sends visitors to the sign-in page and back. The API still checks every request itself. */
export async function requireUser(event: RequestEvent) {
	const me = await event.locals.me();
	if (!me) redirect(303, `/sign-in?next=${encodeURIComponent(event.url.pathname)}`);
	return me;
}
/** The signed-in address, from the token the API just accepted. No extra request. */
export async function myEmail(event: Pick<RequestEvent, 'locals'>): Promise<string> {
	const token = (await event.locals.me()) && (await event.locals.token());
	return token ? (JSON.parse(Buffer.from(token.split('.')[1]!, 'base64url').toString()).email ?? '') : '';
}
export async function requireStaff(event: RequestEvent) {
	const me = await requireUser(event);
	if (me.role === 'member') error(403, 'This area is for the UBuild team.');
	return me;
}
export async function requireAdmin(event: RequestEvent) {
	const me = await requireUser(event);
	if (me.role !== 'administrator') error(403, 'Only administrators can open this page.');
	return me;
}

/** Things only the main administrator may change. */
export async function requireOwner(event: RequestEvent) {
	const me = await requireAdmin(event);
	if (!me.owner) error(403, 'Only the main administrator can open this page.');
	return me;
}

/** Only paths on this site, so a crafted link cannot send people elsewhere. */
export function safeNext(value: string | null, fallback = '/dashboard') {
	return value && /^\/(?![/\\])/.test(value) && !value.includes('\\') ? value : fallback;
}
