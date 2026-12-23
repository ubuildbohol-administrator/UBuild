<script lang="ts">
	import { page } from '$app/state';
	import { PUBLIC_API_URL } from '$app/env/public';
	import Avatar from '#lib/components/Avatar.svelte';
	import PersonName from '#lib/components/PersonName.svelte';
	import PostCover from '#lib/components/PostCover.svelte';
	import ShareButton from '#lib/components/ShareButton.svelte';
	import { date } from '#lib/format.ts';

	let { data } = $props();
	const post = $derived(data.post);
</script>

<svelte:head>
	<title>{post.title} | UBuild blog</title>
	<meta name="description" content={post.excerpt} />
	<link rel="canonical" href="{page.url.origin}/blog/{post.slug}" />
	<meta property="og:title" content={post.title} />
	<meta property="og:description" content={post.excerpt} />
	<meta property="og:type" content="article" />
	<meta property="og:image" content={post.cover ? `${PUBLIC_API_URL}/v1/media/posts/${post.cover}/card` : `${page.url.origin}/share.png`} />
</svelte:head>
<article class="wrap py-8 sm:py-10">
	<div class="mx-auto max-w-3xl">
		<a class="link text-sm" href="/blog">All posts</a>
		<h1 class="mt-3 text-3xl sm:text-5xl">{post.title}</h1>
		<p class="text-muted-foreground mt-3 text-lg">{post.excerpt}</p>
		<div class="mt-6 flex items-center gap-3">
			{#if post.author}<Avatar person={post.author} class="size-11 text-sm" />{/if}
			<div class="min-w-0 flex-1 text-sm">
				{#if post.author}<PersonName person={post.author} class="font-semibold" />{:else}<span class="font-semibold">The UBuild team</span>{/if}
				<p class="text-muted-foreground num">{#if post.published_at}<time datetime={post.published_at}>{date(post.published_at)}</time>, {/if}{post.minutes} min read</p>
			</div>
			<div class="shrink-0"><ShareButton title={post.title} /></div>
		</div>
	</div>
	{#if post.cover}<div class="mx-auto mt-8 aspect-video max-w-5xl overflow-hidden rounded-xl"><PostCover cover={post.cover} variant="full" priority class="size-full" /></div>{/if}
	<!-- Rendered and sanitised by the API. -->
	<div class="prose mx-auto mt-8 max-w-3xl text-lg">{@html post.body_html}</div>
</article>
