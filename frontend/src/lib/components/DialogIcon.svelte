<script lang="ts">
	import CircleQuestionMark from '@lucide/svelte/icons/circle-question-mark';
	import Trash2 from '@lucide/svelte/icons/trash-2';
	import TriangleAlert from '@lucide/svelte/icons/triangle-alert';

	/** The picture on top of a question. */
	let { danger = false, label }: { danger?: boolean; label: string } = $props();
	const Icon = $derived(!danger ? CircleQuestionMark : /^(Delete|Remove)/.test(label) ? Trash2 : TriangleAlert);
</script>

<span class="mb-2 flex size-14 items-center justify-center self-center rounded-full {danger ? 'bg-destructive/12 text-destructive' : 'bg-primary/12 text-primary'}"><Icon class="size-7" aria-hidden="true" /></span>
