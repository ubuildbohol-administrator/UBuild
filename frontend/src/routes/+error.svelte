<script lang="ts">
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.ts';

	const missing = $derived(page.status === 404);
</script>

<svelte:head><title>{missing ? 'Page not found' : 'Something went wrong'} | UBuild</title></svelte:head>
<div class="wrap py-20 text-center">
	<p class="num text-muted-foreground text-sm">Error {page.status}</p>
	<h1 class="mt-2">{missing ? 'We could not find that page' : 'This page could not be shown'}</h1>
	<p class="text-muted-foreground mx-auto mt-3 max-w-md">{page.error?.message === 'Not Found' ? 'The address may be mistyped, or the page was removed.' : page.error?.message}</p>
	<div class="mt-6 flex justify-center gap-2">
		<Button href="/">Go to the homepage</Button>
		<Button variant="outline" href="/discover">Browse projects</Button>
	</div>
</div>
