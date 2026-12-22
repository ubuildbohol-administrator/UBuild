<script lang="ts">
	import Field from './Field.svelte';

	let { error }: { error?: string } = $props();
</script>

<Field id="code" label="Code from the email" {error}>{#snippet children(c)}<input {...c} name="code" inputmode="numeric" autocomplete="one-time-code" maxlength="12" required class="field-input num !text-lg font-semibold tracking-[0.25em]" />{/snippet}</Field>
