<script lang="ts">
	import { enhance } from '$app/forms';
	import { submit } from '#lib/form.ts';
	import type { TaxonomyItem } from '#lib/types.ts';
	import { DEPARTMENT_ICONS } from './DepartmentIcon.svelte';
	import DepartmentIcon from './DepartmentIcon.svelte';
	import Field from './Field.svelte';
	import { Button } from './ui/button/index.ts';
	import * as Dialog from './ui/dialog/index.ts';

	let { kind, item, noun }: { kind: string; item?: TaxonomyItem; noun: string } = $props();
	let open = $state(false);
	let busy = $state(false);
	let errors = $state<Record<string, string>>({});
	let icon = $derived(item?.icon ?? 'graduation-cap');
</script>

<Dialog.Root bind:open onOpenChange={() => (errors = {})}>
	<Dialog.Trigger>{#snippet child({ props })}<Button {...props} variant={item ? 'outline' : 'default'} size={item ? 'sm' : 'default'}>{item ? 'Edit' : `Add ${noun}`}{#if item}<span class="sr-only"> {item.name}</span>{/if}</Button>{/snippet}</Dialog.Trigger>
	<Dialog.Content>
		<Dialog.Header><Dialog.Title>{item ? `Edit ${item.name}` : `Add a ${noun}`}</Dialog.Title><Dialog.Description>{item ? 'Links to it keep working.' : 'It is available right away.'}</Dialog.Description></Dialog.Header>
		<form
			method="POST"
			class="space-y-4"
			use:enhance={(input) => {
				const after = submit({ busy: (b) => (busy = b), success: 'Saved.', done: () => (open = false) })(input);
				return async (event) => {
					errors = event.result.type === 'failure' ? ((event.result.data?.fields ?? {}) as Record<string, string>) : {};
					await (await after)?.(event);
				};
			}}
		>
			{#if item}<input type="hidden" name="id" value={item.id} />{/if}
			<Field id="name" label="Name" error={errors.name}>{#snippet children(c)}<input {...c} name="name" required maxlength={kind === 'tags' ? 40 : 60} defaultValue={item?.name ?? ''} class="field-input" />{/snippet}</Field>
			{#if kind === 'departments'}
				<div class="grid grid-cols-2 gap-4">
					<Field id="abbr" label="Abbreviation" error={errors.abbr}>{#snippet children(c)}<input {...c} name="abbr" required maxlength="6" pattern="[A-Z]&#123;2,6&#125;" title="2 to 6 capital letters" defaultValue={item?.abbr ?? ''} class="field-input" />{/snippet}</Field>
					<Field id="color" label="Color" error={errors.color}>{#snippet children(c)}<input {...c} name="color" type="color" defaultValue={item?.color ?? '#1f3fae'} class="field-input h-10 !p-1" />{/snippet}</Field>
				</div>
				<Field id="icon" label="Icon" error={errors.icon}>{#snippet children(c)}<div class="flex items-center gap-3"><DepartmentIcon name={icon} class="size-6" /><select {...c} name="icon" bind:value={icon} class="field-input">{#each DEPARTMENT_ICONS as name (name)}<option value={name}>{name.replaceAll('-', ' ')}</option>{/each}</select></div>{/snippet}</Field>
			{/if}
			{#if kind !== 'tags'}<Field id="sort_order" label="Position in lists" error={errors.sort_order}>{#snippet children(c)}<input {...c} name="sort_order" type="number" min="0" max="999" defaultValue={item?.sort_order ?? 0} class="field-input" />{/snippet}</Field>{/if}
			<label class="flex items-center gap-2"><input type="checkbox" name="is_active" defaultChecked={item?.is_active ?? true} class="accent-primary size-4" />Can be chosen for new projects</label>
			<Dialog.Footer><Button variant="outline" onclick={() => (open = false)}>Cancel</Button><Button type="submit" disabled={busy}>Save</Button></Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
