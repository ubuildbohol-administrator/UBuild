import { act, get, text } from '#lib/server/api.ts';
import { SOCIALS } from '#lib/socials.ts';
import type { MyProfile } from '#lib/types.ts';
import { error, type RequestEvent } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => ({ profile: await get<MyProfile>(event, '/me/profile') });

/** Each part of the page saves on its own, so the rest is sent back as it was. */
const save = async (event: RequestEvent, changes: Partial<MyProfile>) =>
	act(event, 'PUT', '/me/profile', { ...(await get<MyProfile>(event, '/me/profile')), ...changes }, changes);

export const actions: Actions = {
	username: async (event) => save(event, { handle: text(await event.request.formData(), 'handle') ?? '' }),
	social: async (event) => {
		const form = await event.request.formData();
		const social = SOCIALS.find(({ key }) => key === form.get('site'));
		if (!social) error(400, 'Choose one of the listed sites.');
		return save(event, { [social.key]: text(form, 'link') });
	},
	profile: async (event) => {
		const form = await event.request.formData();
		return save(event, {
			bio: text(form, 'bio') ?? '',
			portfolio_url: text(form, 'portfolio_url'),
			is_public: form.has('is_public'),
			show_achievements: form.has('show_achievements')
		});
	}
};
