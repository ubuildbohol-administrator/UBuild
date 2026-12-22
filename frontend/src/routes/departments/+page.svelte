<script lang="ts">
	import DepartmentList from '#lib/components/DepartmentList.svelte';

	let { data } = $props();
</script>

<svelte:head><title>Departments | UBuild</title><meta name="description" content="Browse student projects by University of Bohol department." /></svelte:head>
<div class="wrap space-y-6 py-8">
	<div><h1>Departments</h1><p class="text-muted-foreground mt-1">A project is listed under its main department and those of its collaborators.</p></div>
	<DepartmentList departments={data.departments} />
</div>
