import type { ErrorBody, PageMeta } from '#lib/types.ts';

export class ApiError extends Error {
	constructor(
		readonly status: number,
		readonly body: ErrorBody
	) {
		super(body.message);
	}
}

async function read(response: Response) {
	const payload = response.status === 204 ? { data: null } : await response.json().catch(() => null);
	if (!response.ok || !payload) {
		throw new ApiError(response.status, payload?.error ?? { code: 'unavailable', message: 'UBuild is not reachable right now. Please try again.' });
	}
	return payload;
}

/** Calls the API from the browser, through this site, so the session cookie does the signing in. */
export async function request<T = null>(method: string, path: string, body?: unknown, signal?: AbortSignal): Promise<{ data: T; meta: PageMeta }> {
	const response = await fetch(`/api${path}`, {
		method,
		signal,
		headers: body === undefined ? {} : { 'content-type': 'application/json' },
		body: body === undefined ? undefined : JSON.stringify(body)
	}).catch((cause) => {
		if (signal?.aborted) throw cause;
		throw new ApiError(0, { code: 'offline', message: 'No connection. Check your internet and try again.' });
	});
	return read(response);
}

/** Files go straight to the API: hosting platforms cap what may pass through a page server. */
export async function upload<T>(api: string, method: 'POST' | 'PUT', path: string, file: File): Promise<T> {
	const { token } = await (await fetch('/session/token')).json();
	if (!token) throw new ApiError(401, { code: 'unauthenticated', message: 'Your session has ended. Sign in again.' });
	const body = new FormData();
	body.append('file', file);
	const response = await fetch(`${api}/v1${path}`, { method, body, headers: { authorization: `Bearer ${token}` } }).catch(() => {
		throw new ApiError(0, { code: 'offline', message: 'The upload was interrupted. Check your internet and try again.' });
	});
	return (await read(response)).data;
}

export const messageOf = (error: unknown) => (error instanceof ApiError ? error.message : 'Something went wrong. Please try again.');
