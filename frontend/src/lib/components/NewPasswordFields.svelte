<script lang="ts">
	import Field from './Field.svelte';

	let { errors }: { errors: Record<string, string> } = $props();
</script>

<Field id="password" label="New password" hint="At least 10 characters, with letters and numbers." error={errors.password}>{#snippet children(c)}<input {...c} name="password" type="password" autocomplete="new-password" required minlength="10" maxlength="72" class="field-input" />{/snippet}</Field>
<Field id="confirm" label="Repeat new password" error={errors.confirm}>{#snippet children(c)}<input {...c} name="confirm" type="password" autocomplete="new-password" required class="field-input" />{/snippet}</Field>
