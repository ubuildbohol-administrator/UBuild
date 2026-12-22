<script lang="ts">
	import Share2 from '@lucide/svelte/icons/share-2';
	import { page } from '$app/state';
	import { toast } from '#lib/toast.svelte.ts';
	import { Button } from './ui/button/index.ts';

	let { title }: { title: string } = $props();

	async function share() {
		const url = page.url.origin + page.url.pathname;
		if (navigator.share && matchMedia('(pointer: coarse)').matches) {
			await navigator.share({ title, url }).catch(() => {}); // closing the share sheet is not an error
			return;
		}
		await navigator.clipboard.writeText(url).then(
			() => toast('Link copied.'),
			() => toast('Could not copy the link. Copy it from the address bar.', 'error')
		);
	}
</script>

<Button variant="outline" class="w-full" onclick={share}><Share2 aria-hidden="true" />Share</Button>
