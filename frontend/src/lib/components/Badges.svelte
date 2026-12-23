<script lang="ts" module>
	import Crown from '@lucide/svelte/icons/crown';
	import Heart from '@lucide/svelte/icons/heart';
	import Layers from '@lucide/svelte/icons/layers';
	import Lightbulb from '@lucide/svelte/icons/lightbulb';
	import Sprout from '@lucide/svelte/icons/sprout';
	import ShieldCheck from '@lucide/svelte/icons/shield-check';
	import Trophy from '@lucide/svelte/icons/trophy';

	/** Same keys and order as app.badges in the database. The rules page lists them too. */
	export const BADGES: Record<string, { label: string; about: string; icon: typeof Crown; color: string }> = {
		founder: { label: 'Founder', about: 'Started UBuild. Given by the UBuild team.', icon: Crown, color: 'text-gold fill-gold' },
		admin: { label: 'Administrator', about: 'Runs UBuild: checks accounts and keeps the site in order.', icon: ShieldCheck, color: 'text-primary' },
		weekly_winner: { label: 'Weekly winner', about: 'Had a project that finished a week in first place.', icon: Trophy, color: 'text-gold' },
		top_contributor: { label: 'Top contributor', about: 'One of the three people with the most published projects, two or more.', icon: Layers, color: 'text-primary' },
		top_fan: { label: 'Top fan', about: 'One of the three people who commented on or reviewed the most projects of others in the last 30 days, three or more.', icon: Heart, color: 'text-destructive fill-destructive' },
		creator: { label: 'Creator', about: 'Published a project here, alone or in a team.', icon: Lightbulb, color: 'text-primary' },
		early_member: { label: 'Early member', about: 'One of the first 100 people to join.', icon: Sprout, color: 'text-success' }
	};
</script>

<script lang="ts">
	let { badges, max }: { badges: string[] | undefined; max?: number } = $props();
	const shown = $derived((badges ?? []).filter((b) => BADGES[b]).slice(0, max));
</script>

{#if shown.length}
	<ul class="flex flex-wrap gap-1.5" aria-label="Badges">
		{#each shown as key (key)}
			{const { label, about, icon: Icon, color } = $derived(BADGES[key]!)}
			<li class="bg-muted text-foreground inline-flex items-center gap-1.5 rounded-full py-1 pr-3 pl-2 text-xs font-semibold" title={about}><Icon class="size-3.5 {color}" aria-hidden="true" />{label}</li>
		{/each}
	</ul>
{/if}
