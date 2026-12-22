<script lang="ts">
	import Bookmark from '@lucide/svelte/icons/bookmark';
	import { messageOf, request } from '#lib/client.ts';
	import { toast } from '#lib/toast.svelte.ts';
	import { Button } from './ui/button/index.ts';

	let { projectId, bookmarked, signInHref }: { projectId: string; bookmarked: boolean; signInHref?: string } = $props();
	let saved = $derived(bookmarked);

	async function toggle(event: SubmitEvent) {
		event.preventDefault();
		const before = saved;
		saved = !before;
		try {
			await request(before ? 'DELETE' : 'PUT', `/projects/${projectId}/bookmark`);
		} catch (error) {
			saved = before;
			toast(messageOf(error), 'error');
		}
	}
</script>

{#if signInHref}
	<Button variant="outline" href={signInHref} class="w-full"><Bookmark aria-hidden="true" />Bookmark</Button>
{:else}
	<form method="POST" action="?/bookmark" onsubmit={toggle}>
		<input type="hidden" name="active" value={saved ? '' : 'yes'} />
		<Button type="submit" variant="outline" class="w-full" aria-pressed={saved}><Bookmark class={saved ? 'fill-current' : ''} aria-hidden="true" />{saved ? 'Bookmarked' : 'Bookmark'}</Button>
	</form>
{/if}
