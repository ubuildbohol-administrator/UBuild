<script lang="ts">
	import type { Contributor } from '#lib/types.ts';
	import Avatar from './Avatar.svelte';
	import PersonName from './PersonName.svelte';
	import { Button } from './ui/button/index.ts';
	import * as Dialog from './ui/dialog/index.ts';

	/** A C holding an O and a partner's picture beside the owner's name. It opens the list of everyone on the project. */
	let { team = [], title, class: className = '' }: { team?: Contributor[]; title: string; class?: string } = $props();
	let open = $state(false);
	const others = $derived(team.slice(1));
</script>

{#if others.length}
	<!-- The mark is small, so its touch area reaches past its edge. -->
	<button
		type="button"
		onclick={() => (open = true)}
		aria-haspopup="dialog"
		class="hover:bg-muted relative z-10 inline-flex shrink-0 items-center gap-1 rounded-full py-0.5 pr-0.5 pl-1 transition-colors before:absolute before:-inset-2.5 {className}"
	>
		<span class="sr-only">Collaboration of {team.length} people. See who worked on {title}</span>
		<svg viewBox="0 0 29 18" class="h-4 w-auto" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" aria-hidden="true">
			<path d="M12.2 2.8a7 7 0 1 0 0 12.4" /><circle cx="20.4" cy="9" r="7" />
		</svg>
		<Avatar person={others[0]!.person} class="size-5 text-[0.5rem]" plain />
		{#if others.length > 1}<span class="num text-muted-foreground pr-1 text-xs font-semibold" aria-hidden="true">+{others.length - 1}</span>{/if}
	</button>
	<Dialog.Root bind:open>
		<Dialog.Content class="gap-0 rounded-xl p-0 sm:max-w-md">
			<Dialog.Header class="border-b px-6 py-5 text-center sm:text-center">
				<Dialog.Title class="text-xl">Collaborators</Dialog.Title>
				<Dialog.Description class="px-4">Who worked on {title}</Dialog.Description>
			</Dialog.Header>
			<ul class="space-y-11 px-6 pt-10 pb-9 sm:px-8">
				{#each team as { person, role_title } (person.id)}
					<li class="flex items-center gap-5">
						<Avatar {person} class="size-14 text-base" />
						<div class="min-w-0 flex-1">
							<p class="flex text-base"><PersonName {person} class="font-semibold" /></p>
							<p class="text-muted-foreground mt-0.5 text-sm wrap-break-word">{role_title}</p>
						</div>
						<Button size="sm" href="/u/{person.handle}" onclick={() => (open = false)} aria-label="Profile of {person.name}">Profile</Button>
					</li>
				{/each}
			</ul>
		</Dialog.Content>
	</Dialog.Root>
{/if}
