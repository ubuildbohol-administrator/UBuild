<script lang="ts">
	import { enhance } from '$app/forms';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { count, plural } from '#lib/format.ts';
	import { submit } from '#lib/form.ts';

	let { data, form } = $props();
	const o = $derived(data.overview);
	const admin = $derived(data.me.role === 'administrator');
	const todo = $derived(
		[
			{ n: o.pending_projects, label: 'projects to review', href: '/admin/review', show: true },
			{ n: o.open_reports, label: 'open reports', href: '/admin/reports', show: true },
			{ n: o.pending_users, label: 'people to verify', href: '/admin/users?status=pending', show: admin },
			{ n: o.deletion_requests, label: 'deletion requests', href: '/admin/users?status=deletion', show: data.me.owner }
		].filter((t) => t.show)
	);
</script>

<svelte:head><title>Administration | UBuild</title></svelte:head>
<div class="space-y-8">
	<h1>Administration</h1>
	<section aria-labelledby="todo">
		<h2 id="todo" class="mb-3">Waiting for you</h2>
		<ul class="blocks sm:grid-cols-2">{#each todo as item (item.href)}<li class="hover:!bg-muted relative"><strong class="num text-2xl {item.n ? '' : 'text-muted-foreground'}">{count(item.n)}</strong> <a href={item.href} class="after:absolute after:inset-0">{item.label}</a></li>{/each}</ul>
	</section>
	<section aria-labelledby="totals">
		<h2 id="totals" class="mb-3">Platform</h2>
		<dl class="blocks grid-cols-3">{#each [['Members', o.users], ['Published projects', o.published_projects], ['Suspended', o.suspended_users]] as const as [label, value] (label)}<div><dt class="text-muted-foreground text-sm">{label}</dt><dd class="num text-xl font-bold">{count(value)}</dd></div>{/each}</dl>
	</section>
	{#if data.me.owner}
		<section aria-labelledby="weeks">
			<h2 id="weeks">Leaderboard archive</h2>
			<p class="text-muted-foreground mt-1 mb-3">Finished weeks are archived automatically within ten minutes. Use this only if a week is missing. Repeating it changes nothing.</p>
			<form method="POST" action="?/archive" use:enhance={submit()}><Button type="submit" variant="outline">Archive finished weeks now</Button></form>
			{#if form && 'weeks' in form}<p class="mt-2" role="status">{form.weeks ? `${plural(form.weeks ?? 0, 'week')} archived.` : 'Everything was already archived.'}</p>{/if}
		</section>
	{/if}
</div>
