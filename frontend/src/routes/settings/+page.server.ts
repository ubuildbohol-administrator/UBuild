import { act, get, text } from '#lib/server/api.ts';
import type { MyProfile } from '#lib/types.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => ({ profile: await get<MyProfile>(event, '/me/profile') });
export const actions: Actions = {
	default: async (event) => {
		const form = await event.request.formData();
		const profile = {
			handle: text(form, 'handle'),
			bio: text(form, 'bio') ?? '',
			github_url: text(form, 'github_url'),
			linkedin_url: text(form, 'linkedin_url'),
			portfolio_url: text(form, 'portfolio_url'),
			is_public: form.has('is_public'),
			show_achievements: form.has('show_achievements')
		};
		return act(event, 'PUT', '/me/profile', profile, profile);
	}
};
