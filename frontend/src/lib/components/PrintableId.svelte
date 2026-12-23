<script lang="ts">
	import FileDown from '@lucide/svelte/icons/file-down';
	import { memberNo } from '#lib/format.ts';
	import { toast } from '#lib/toast.svelte.ts';
	import type { MemberCard, Person } from '#lib/types.ts';
	import MemberId from './MemberId.svelte';
	import { Button } from './ui/button/index.ts';

	/** For administrators: a card with the files to print it from. */
	let { person, card, qr }: { person: Person; card: Pick<MemberCard, 'number' | 'joined_at' | 'confirmed'>; qr: string } = $props();
	let scene = $state<HTMLElement>();
	let busy = $state<number>();

	async function save(bleed: number) {
		if (busy !== undefined || !scene) return;
		busy = bleed;
		try {
			const { savePdf } = await import('#lib/card-pdf.ts');
			await savePdf(scene, `${memberNo(card)}${bleed ? '-to-cut' : ''}`, bleed);
		} catch (cause) {
			console.error('Card PDF', cause);
			toast('The PDF could not be made. Check your connection and try again.', 'error');
		}
		busy = undefined;
	}
</script>

<div bind:this={scene}><MemberId {person} {card} {qr} /></div>
<div class="mt-5 flex flex-wrap justify-center gap-2">
	<Button variant="outline" onclick={() => save(0)} aria-busy={busy === 0}><FileDown aria-hidden="true" />PDF, exact card size</Button>
	<Button variant="outline" onclick={() => save(3)} aria-busy={busy === 3}><FileDown aria-hidden="true" />PDF with 3 mm to cut off</Button>
</div>
