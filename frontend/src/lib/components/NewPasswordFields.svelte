<script lang="ts">
	import Field from './Field.svelte';
	import PasswordInput from './PasswordInput.svelte';

	let { errors }: { errors: Record<string, string> } = $props();
</script>

<Field id="password" label="New password" hint="At least 10 characters, with letters and numbers." error={errors.password}>{#snippet children(c)}<PasswordInput {...c} name="password" autocomplete="new-password" required minlength={10} maxlength={72} />{/snippet}</Field>
<Field id="confirm" label="Repeat new password" error={errors.confirm}>{#snippet children(c)}<PasswordInput {...c} name="confirm" autocomplete="new-password" required />{/snippet}</Field>
