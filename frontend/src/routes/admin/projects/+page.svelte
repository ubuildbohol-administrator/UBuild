<script lang="ts">
	import { enhance } from '$app/forms';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import ListFilter from '#lib/components/ListFilter.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import StateBadge from '#lib/components/StateBadge.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { count, PROJECT_STATE } from '#lib/format.ts';
	import { submit } from '#lib/form.ts';

	let { data } = $props();
</script>

<svelte:head><title>Projects | UBuild administration</title></svelte:head>
<div class="space-y-4">
	<h1>Projects</h1>
	<ListFilter options={[['', 'All'], ['published', 'Published'], ['archived', 'Archived']]} search="Search by title" />
	{#if data.projects.length}
		<div class="table-wrap" tabindex="0" role="region" aria-label="Projects">
			<table class="data-table">
				<thead><tr><th scope="col">Title</th><th scope="col">Owner</th><th scope="col">State</th><th scope="col">Votes</th><th scope="col">Actions</th></tr></thead>
				<tbody>
					{#each data.projects as project (project.id)}
						<tr>
							<td>{#if project.state === 'published'}<a class="font-semibold hover:underline" href="/projects/{project.slug}">{project.title}</a>{:else}<span class="font-semibold">{project.title}</span>{/if}</td>
							<td>{project.owner.name}</td>
							<td><StateBadge state={project.state} label={project.featured ? 'In Spotlight' : (PROJECT_STATE[project.state] ?? '')} /></td>
							<td class="num">{count(project.votes)}</td>
							<td>
								<div class="flex gap-1">
									{#if data.me.role === 'administrator' && project.state === 'published'}
										<form method="POST" action="?/feature" use:enhance={submit({ success: project.featured ? 'Removed from Spotlight.' : 'Added to Spotlight.' })}><input type="hidden" name="project" value={project.id} /><input type="hidden" name="featured" value={project.featured ? '' : 'yes'} /><Button type="submit" variant="outline" size="sm">{project.featured ? 'Remove from Spotlight' : 'Add to Spotlight'}</Button></form>
									{/if}
									<form method="POST" action="?/archive" use:enhance={submit({ success: project.state === 'archived' ? 'Project restored.' : 'Project archived.' })}>
										<input type="hidden" name="project" value={project.id} /><input type="hidden" name="archived" value={project.state === 'archived' ? '' : 'yes'} />
										<Button type="submit" variant="ghost" size="sm">{project.state === 'archived' ? 'Restore' : 'Archive'}</Button>
									</form>
								</div>
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
		<Pagination meta={data.paging} />
	{:else}<EmptyState title="No projects match" />{/if}
</div>
