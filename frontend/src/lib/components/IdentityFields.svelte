<script lang="ts">
	import { AFFILIATION } from '#lib/format.ts';
	import type { Department } from '#lib/types.ts';
	import Field from './Field.svelte';
	import StudentIdInput from './StudentIdInput.svelte';

	/** Shared by registration and the identity settings. */
	type Props = { values: Record<string, string | null | undefined>; errors: Record<string, string>; departments: Department[] };
	let { values, errors, departments }: Props = $props();
</script>

<div class="grid gap-4 sm:grid-cols-2">
	<Field id="first_name" label="First name" error={errors.first_name}>{#snippet children(c)}<input {...c} name="first_name" autocomplete="given-name" required maxlength="60" class="field-input" defaultValue={values.first_name ?? ''} />{/snippet}</Field>
	<Field id="middle_name" label="Middle name" optional error={errors.middle_name}>{#snippet children(c)}<input {...c} name="middle_name" autocomplete="additional-name" maxlength="60" class="field-input" defaultValue={values.middle_name ?? ''} />{/snippet}</Field>
	<Field id="surname" label="Surname" error={errors.surname}>{#snippet children(c)}<input {...c} name="surname" autocomplete="family-name" required maxlength="60" class="field-input" defaultValue={values.surname ?? ''} />{/snippet}</Field>
	<Field id="birthdate" label="Birthdate" error={errors.birthdate}>{#snippet children(c)}<input {...c} name="birthdate" type="date" autocomplete="bday" required min="1920-01-01" class="field-input" defaultValue={values.birthdate ?? ''} />{/snippet}</Field>
	<Field id="phone" label="Phone number" error={errors.phone}>{#snippet children(c)}<input {...c} name="phone" type="tel" autocomplete="tel" required placeholder="0917 123 4567" class="field-input" defaultValue={values.phone ?? ''} />{/snippet}</Field>
	<Field id="student_id" label="Student ID" hint="Nine digits. Alumni use the ID they had." error={errors.student_id}>{#snippet children(c)}<StudentIdInput {...c} required value={values.student_id ?? ''} />{/snippet}</Field>
	<fieldset class="space-y-1.5">
		<legend class="mb-1.5 text-sm font-semibold">You are</legend>
		<div class="flex gap-5 pt-2">
			{#each Object.entries(AFFILIATION) as [value, label] (value)}
				<label class="flex items-center gap-2"><input type="radio" name="affiliation" {value} required defaultChecked={(values.affiliation ?? 'student') === value} class="accent-primary size-4" />{label}</label>
			{/each}
		</div>
		{#if errors.affiliation}<p class="text-destructive text-sm font-medium">{errors.affiliation}</p>{/if}
	</fieldset>
	<Field id="department_id" label="Department" error={errors.department_id}>
		{#snippet children(c)}
			<select {...c} name="department_id" required class="field-input" value={values.department_id ?? ''}>
				<option value="" disabled>Choose your department</option>
				{#each departments as d (d.id)}<option value={d.id}>{d.name}</option>{/each}
			</select>
		{/snippet}
	</Field>
</div>
