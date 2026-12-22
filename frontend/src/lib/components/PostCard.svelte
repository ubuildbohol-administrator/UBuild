<script lang="ts">
	import { date } from '#lib/format.ts';
	import type { PostCard } from '#lib/types.ts';
	import Avatar from './Avatar.svelte';
	import PostCover from './PostCover.svelte';

	/** `wide` is for the newest post, which leads the page. */
	let { post, wide = false }: { post: PostCard; wide?: boolean } = $props();
</script>

<article class="panel group relative flex h-full flex-col p-2 {wide ? 'md:flex-row' : ''}">
	<div class="aspect-video shrink-0 overflow-hidden rounded-lg {wide ? 'md:w-1/2' : ''}"><PostCover cover={post.cover} priority={wide} class="size-full transition-transform duration-500 group-hover:scale-[1.02]" /></div>
	<div class="flex min-w-0 flex-1 flex-col gap-2 p-4 {wide ? 'md:justify-center md:p-8' : ''}">
		<h2 class={wide ? 'text-2xl sm:text-3xl' : 'text-lg leading-snug'}><a href="/blog/{post.slug}" class="group-hover:underline after:absolute after:inset-0">{post.title}</a></h2>
		<p class="text-muted-foreground {wide ? 'line-clamp-3 text-lg' : 'line-clamp-2 text-sm'}">{post.excerpt}</p>
		<div class="flex items-center gap-2.5 pt-2 text-sm {wide ? '' : 'mt-auto'}">
			{#if post.author}<Avatar person={post.author} class="size-8 text-xs" />{/if}
			<p class="min-w-0"><span class="block truncate font-semibold">{post.author?.name ?? 'The UBuild team'}</span><span class="text-muted-foreground num block">{post.published_at ? date(post.published_at) : 'Draft'}, {post.minutes} min read</span></p>
		</div>
	</div>
</article>
