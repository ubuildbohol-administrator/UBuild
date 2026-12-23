<script lang="ts">
	import FileDown from '@lucide/svelte/icons/file-down';
	import type { Snippet } from 'svelte';
	import { toast } from '#lib/toast.svelte.ts';
	import type { MemberCard, Person } from '#lib/types.ts';
	import MemberId from './MemberId.svelte';
	import { Button } from './ui/button/index.ts';

	type Props = {
		person: Person;
		card: Pick<MemberCard, 'number' | 'student_id' | 'joined_at' | 'confirmed'>;
		qr: string;
		/** Whether to offer the file to print the card from. */
		print?: boolean;
		/** More buttons for the row under the card. */
		children?: Snippet;
	};
	let { person, card, qr, print = true, children }: Props = $props();
	let scene = $state<HTMLElement>();
	let busy = $state(false);

	async function save() {
		if (busy || !scene) return;
		busy = true;
		try {
			const { savePdf } = await import('#lib/card-pdf.ts');
			// Named after the username: file names get shared, and the number on the card is private.
			await savePdf(scene, `ubuild-id-${person.handle}`);
		} catch (cause) {
			console.error('Card PDF', cause);
			toast('The PDF could not be made. Check your connection and try again.', 'error');
		}
		busy = false;
	}
</script>

<div bind:this={scene}><MemberId {person} {card} {qr} /></div>
<div class="mt-5 flex flex-wrap justify-center gap-2">
	{#if print}<Button onclick={save} aria-busy={busy}><FileDown aria-hidden="true" />Download PDF</Button>{/if}
	{@render children?.()}
</div>
