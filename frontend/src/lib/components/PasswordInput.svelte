<script lang="ts">
	import Eye from '@lucide/svelte/icons/eye';
	import EyeOff from '@lucide/svelte/icons/eye-off';
	import type { HTMLInputAttributes } from 'svelte/elements';

	let props: Omit<HTMLInputAttributes, 'type' | 'class'> = $props();
	let shown = $state(false);
</script>

<div class="relative">
	<input {...props} type={shown ? 'text' : 'password'} autocapitalize="none" autocorrect="off" spellcheck="false" class="field-input !pr-12" />
	<button type="button" onclick={() => (shown = !shown)} aria-pressed={shown} aria-controls={props.id} class="text-muted-foreground hover:text-foreground absolute inset-y-0 right-0 flex w-12 items-center justify-center rounded-md transition-colors">
		{#if shown}<EyeOff class="size-5" aria-hidden="true" />{:else}<Eye class="size-5" aria-hidden="true" />{/if}<span class="sr-only">Show password</span>
	</button>
</div>
