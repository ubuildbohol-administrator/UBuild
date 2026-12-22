import { API_URL, PROXY_SECRET } from '$app/env/private';
import { error, fail, type RequestEvent } from '@sveltejs/kit';
import type { ErrorBody, PageMeta } from '#lib/types.ts';

export type Failure = { ok: false; status: number; error: ErrorBody };
export type Result<T> = { ok: true; data: T; meta: PageMeta } | Failure;

const DOWN: Failure = {
	ok: false,
	status: 503,
	error: { code: 'unavailable', message: 'UBuild is not reachable right now. Please try again in a moment.' }
};

/** Headers that tell the API who is asking, and from where. */
export function identity(event: RequestEvent, token: string | null): Record<string, string> {
	return {
		...(token && { authorization: `Bearer ${token}` }),
		'x-ubuild-proxy-secret': PROXY_SECRET,
		'x-ubuild-client-ip': event.getClientAddress()
	};
}

export async function call<T = null>(
	event: RequestEvent,
	method: 'GET' | 'POST' | 'PUT' | 'DELETE',
	path: string,
	body?: unknown,
	options: { anonymous?: boolean } = {}
): Promise<Result<T>> {
	let response: Response;
	let payload;
	try {
		const token = options.anonymous ? null : await event.locals.token();
		response = await fetch(`${API_URL}/v1${path}`, {
			method,
			headers: { ...identity(event, token), ...(body !== undefined && { 'content-type': 'application/json' }) },
			body: body === undefined ? undefined : JSON.stringify(body),
			signal: AbortSignal.timeout(15_000)
		});
		payload = response.status === 204 ? { data: null } : await response.json();
	} catch (cause) {
		console.error('API request failed', method, path.split('?')[0], cause instanceof Error ? cause.message : cause);
		return DOWN;
	}
	return response.ok ? { ok: true, ...payload } : { ok: false, status: response.status, error: payload.error };
}

/** For load functions: returns the data or shows the error page. */
export async function get<T>(event: RequestEvent, path: string, options?: { anonymous?: boolean }): Promise<T> {
	return (await list<T>(event, path, options)).data;
}
export async function list<T>(event: RequestEvent, path: string, options?: { anonymous?: boolean }) {
	const result = await call<T>(event, 'GET', path, undefined, options);
	if (!result.ok) error(result.status, result.error.message);
	return result;
}

/** For form actions: runs a change and turns a refusal into a form error, keeping what was typed. */
export async function act(
	event: RequestEvent,
	method: 'POST' | 'PUT' | 'DELETE',
	path: string,
	body?: unknown,
	keep: Record<string, unknown> = {}
) {
	const result = await call<unknown>(event, method, path, body);
	return result.ok ? { success: true as const } : refuse(result, keep);
}
export function refuse(failure: Failure, keep: Record<string, unknown> = {}) {
	return fail(failure.status, { message: failure.error.message, fields: failure.error.fields ?? {}, values: keep });
}

/** A trimmed text field, or null when it is empty. */
export function text(form: FormData, name: string): string | null {
	const value = form.get(name);
	return typeof value === 'string' && value.trim() ? value.trim() : null;
}

/** Builds `/path?a=b`, leaving out empty values. */
export function query(path: string, params: Record<string, string | number | null | undefined>) {
	const search = new URLSearchParams();
	for (const [key, value] of Object.entries(params)) if (value) search.set(key, String(value));
	return search.size ? `${path}?${search}` : path;
}
