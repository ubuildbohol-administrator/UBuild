<script lang="ts">
	let { state, label }: { state: string; label: string } = $props();
	const TONE: Record<string, string> = {
		published: 'text-success',
		verified: 'text-success',
		approved: 'text-success',
		pending: 'text-warning',
		pending_review: 'text-warning',
		rejected: 'text-destructive',
		suspended: 'text-destructive'
	};
</script>

<span class="bg-card inline-flex shrink-0 items-center gap-1.5 rounded-sm border px-2 py-0.5 text-xs font-semibold {TONE[state] ?? 'text-muted-foreground'}"><span class="size-1.5 rounded-full bg-current" aria-hidden="true"></span>{label}</span>
