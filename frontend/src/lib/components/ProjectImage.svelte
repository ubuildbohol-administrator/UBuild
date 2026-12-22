<script lang="ts">
	import { PUBLIC_API_URL } from '$app/env/public';

	type Props = {
		image: { id: string; width: number; height: number };
		alt: string;
		variant?: 'card' | 'full' | 'thumb';
		/** Drafts are private, so they load through this site, which knows who is signed in. */
		draft?: boolean;
		/** For the one image at the top of the page. */
		priority?: boolean;
		sizes?: string;
		class?: string;
	};
	let { image, alt, variant = 'card', draft = false, priority = false, sizes, class: className = '' }: Props = $props();
	const base = $derived(draft ? '/media/images' : `${PUBLIC_API_URL}/v1/media/images`);
	const WIDTH = { thumb: 400, card: 800, full: 2000 };
	const width = (name: keyof typeof WIDTH) => Math.round(image.width * Math.min(1, WIDTH[name] / Math.max(image.width, image.height)));
</script>

<img
	src="{base}/{image.id}/{variant}"
	srcset={sizes ? `${base}/${image.id}/thumb ${width('thumb')}w, ${base}/${image.id}/card ${width('card')}w${variant === 'full' ? `, ${base}/${image.id}/full ${width('full')}w` : ''}` : undefined}
	{sizes}
	{alt}
	width={image.width}
	height={image.height}
	loading={priority ? 'eager' : 'lazy'}
	fetchpriority={priority ? 'high' : undefined}
	decoding="async"
	class={className}
/>
