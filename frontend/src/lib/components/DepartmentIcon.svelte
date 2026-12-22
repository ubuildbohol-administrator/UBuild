<script lang="ts" module>
	/** Icons an administrator can give a department. Anything else shows the graduation cap. */
	export const DEPARTMENT_ICONS = ['cpu', 'zap', 'map', 'building-2', 'plane', 'code', 'cog', 'palette', 'drafting-compass', 'flask-conical', 'heart-pulse', 'graduation-cap'];
</script>

<script lang="ts">
	// One shared file instead of icon components: lists show dozens of these, and components made phones slow to start.
	import sprite from '#lib/department-icons.svg?no-inline';

	let { name, class: className = 'size-4' }: { name: string; class?: string } = $props();
</script>

<svg class={className} aria-hidden="true"><use href="{sprite}#{DEPARTMENT_ICONS.includes(name) ? name : 'graduation-cap'}" /></svg>
