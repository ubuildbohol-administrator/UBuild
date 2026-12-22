<script lang="ts">
	import ChevronDown from '@lucide/svelte/icons/chevron-down';
	import { Button } from './ui/button/index.ts';

	/** `html` must already be sanitised: the API renders and cleans the author's Markdown. */
	let { html }: { html: string } = $props();
	let open = $state(false);
	let overflows = $state(false);
	let body: HTMLElement;

	const LINES = 6;
	$effect(() => {
		html;
		const measure = () => {
			// Allow a little slack, so nobody opens "Read more" for half a line.
			overflows = body.scrollHeight > parseFloat(getComputedStyle(body).lineHeight) * LINES + 16;
		};
		const observer = new ResizeObserver(measure);
		observer.observe(body);
		return () => observer.disconnect();
	});
</script>

<div>
	<div
		bind:this={body}
		id="description"
		class={['prose relative overflow-hidden', { fade: overflows && !open }]}
		style:max-height={open ? 'none' : `calc(1.65em * ${LINES} + 16px)`}
	>
		{@html html}
	</div>
	<!-- Without scripts the whole text shows. -->
	<noscript><style>#description { max-height: none !important; }</style></noscript>
	{#if overflows}
		<Button variant="link" class="mt-1 !px-0" aria-expanded={open} aria-controls="description" onclick={() => (open = !open)}>
			{open ? 'Read less' : 'Read more'}<ChevronDown class="transition-transform {open ? 'rotate-180' : ''}" aria-hidden="true" />
		</Button>
	{/if}
</div>

<style>
	.fade {
		mask-image: linear-gradient(to bottom, black 65%, transparent);
	}
</style>
