<script lang="ts">
	import { PUBLIC_API_URL } from '$app/env/public';

	/** The picture of a blog post, or a plain block in the brand's colours. `draft` ones are private. */
	type Props = { cover?: string | null; variant?: 'card' | 'full'; draft?: boolean; priority?: boolean; class?: string };
	let { cover, variant = 'card', draft = false, priority = false, class: className = '' }: Props = $props();
</script>

{#if cover}
	<img src="{draft ? '/media' : `${PUBLIC_API_URL}/v1/media`}/posts/{cover}/{variant}" alt="" loading={priority ? 'eager' : 'lazy'} fetchpriority={priority ? 'high' : undefined} decoding="async" class="bg-muted object-cover {className}" />
{:else}
	<!-- The U of the logo, without letters around it. -->
	<svg viewBox="-150 -110 706 698" class="bg-muted text-primary {className}" preserveAspectRatio="xMidYMid meet" aria-hidden="true">
		<path fill="currentColor" d="M0 0h127v97H0zM0 108h127v97H0zM279 108h127v97H279zM0 216h127v67a76 76 0 0 0 7 31H0zM406 216H279v67a76 76 0 0 1-7 31h134zM0 324h139a76 76 0 0 0 128 0h139a155 155 0 0 1-155 155h-96A155 155 0 0 1 0 324z" />
		<path fill="var(--gold)" d="M279 0h127v97H279z" />
	</svg>
{/if}
