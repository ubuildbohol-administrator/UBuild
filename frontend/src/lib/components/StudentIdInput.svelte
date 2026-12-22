<script lang="ts">
	import { caretAfter, formatStudentId } from '#lib/student-id.ts';

	let { value = '', ...rest }: { value?: string; [key: string]: unknown } = $props();

	function format(event: Event & { currentTarget: HTMLInputElement }) {
		const input = event.currentTarget;
		const before = input.value.slice(0, input.selectionStart ?? undefined).replace(/\D/g, '').length;
		input.value = formatStudentId(input.value);
		// Someone editing in the middle keeps their place.
		const caret = caretAfter(input.value, before);
		input.setSelectionRange(caret, caret);
	}
</script>

<input class="field-input num" name="student_id" inputmode="numeric" autocomplete="off" placeholder="22-2124-474" defaultValue={value} oninput={format} {...rest} />
