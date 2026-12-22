<script lang="ts">
	import Play from '@lucide/svelte/icons/play';

	let { id, title }: { id: string; title: string } = $props();
	let playing = $state(false);
	let frame = $state<HTMLIFrameElement>();
	$effect(() => frame?.focus());
</script>

<!-- The player loads only when asked for: it is heavy, and it would let YouTube track every visitor. -->
<div class="relative aspect-video overflow-hidden rounded-lg border bg-[#0d1220]">
	{#if playing}
		<iframe
			bind:this={frame}
			src="https://www.youtube-nocookie.com/embed/{id}?rel=0"
			title="Video: {title}"
			allow="accelerometer; encrypted-media; gyroscope; picture-in-picture; fullscreen"
			allowfullscreen
			referrerpolicy="strict-origin-when-cross-origin"
			class="size-full"
		></iframe>
	{:else}
		<img src="https://i.ytimg.com/vi/{id}/hqdefault.jpg" alt="" width="480" height="360" loading="lazy" referrerpolicy="no-referrer" class="size-full object-cover opacity-80" />
		<button type="button" onclick={() => (playing = true)} class="group absolute inset-0 flex items-center justify-center -outline-offset-4">
			<span class="bg-primary text-primary-foreground flex items-center gap-2 rounded-lg px-5 py-3 font-semibold shadow-lg transition-transform group-hover:scale-105">
				<Play class="size-5 fill-current" aria-hidden="true" />Play video<span class="sr-only">: {title}</span>
			</span>
		</button>
		<noscript><a class="link absolute bottom-2 left-2" href="https://www.youtube.com/watch?v={id}">Watch on YouTube</a></noscript>
	{/if}
</div>
