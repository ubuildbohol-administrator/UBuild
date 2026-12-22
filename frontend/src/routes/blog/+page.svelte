<script lang="ts">
	import BookOpen from '@lucide/svelte/icons/book-open';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import PostCard from '#lib/components/PostCard.svelte';

	let { data } = $props();
	const lead = $derived(data.paging.page === 1 ? data.posts[0] : undefined);
	const others = $derived(lead ? data.posts.slice(1) : data.posts);
</script>

<svelte:head><title>Blog | UBuild</title><meta name="description" content="Guides and lessons from University of Bohol builders to the students who come next." /></svelte:head>
<div class="wrap space-y-6 py-8 sm:py-10">
	<div><h1>Blog</h1><p class="text-muted-foreground mt-2 text-lg">Guides and lessons for the students who build next.</p></div>
	{#if lead}<PostCard post={lead} wide />{/if}
	{#if others.length}<ul class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">{#each others as post (post.id)}<li class="sharpen min-w-0"><PostCard {post} /></li>{/each}</ul>{/if}
	{#if data.posts.length}<Pagination meta={data.paging} />{:else}<EmptyState icon={BookOpen} title="No posts yet" text="The UBuild team will share guides and lessons here." />{/if}
</div>
