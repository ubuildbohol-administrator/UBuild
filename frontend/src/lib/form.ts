import type { SubmitFunction } from '$app/forms';
import { toast } from './toast.svelte.ts';

/** What every form action returns when it refuses. */
export type FormResult = { message?: string; fields?: Record<string, string>; values?: Record<string, any>; success?: boolean } | null | undefined;

/** `use:enhance={submit(...)}`: marks the form busy, reports the outcome, and keeps what was typed. */
export function submit(options: { busy?: (value: boolean) => void; success?: string; done?: () => void; reset?: boolean; quiet?: boolean } = {}): SubmitFunction {
	return ({ formElement }) => {
		options.busy?.(true);
		return async ({ result, update }) => {
			await update({ reset: options.reset ?? false });
			options.busy?.(false);
			if (result.type === 'success' || result.type === 'redirect') {
				if (options.success) toast(options.success);
				options.done?.();
			} else if (result.type === 'failure') {
				if (!options.quiet && result.data?.message) toast(result.data.message, 'error');
				requestAnimationFrame(() => formElement.querySelector<HTMLElement>('[aria-invalid="true"]')?.focus());
			} else if (result.type === 'error') {
				toast(result.error.message ?? 'Something went wrong. Please try again.', 'error');
			}
		};
	};
}
