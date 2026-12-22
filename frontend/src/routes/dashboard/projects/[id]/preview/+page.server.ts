import { get } from '#lib/server/api.ts';
import type { Meta, Preview } from '#lib/types.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const [preview, meta] = await Promise.all([get<Preview>(event, `/projects/${encodeURIComponent(event.params.id)}/preview`), get<Meta>(event, '/meta', { anonymous: true })]);
	return { preview, meta };
};
