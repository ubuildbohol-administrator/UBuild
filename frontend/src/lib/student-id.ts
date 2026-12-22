/** Turns whatever was typed or pasted into `22-2124-474`, adding hyphens as digits arrive. */
export function formatStudentId(value: string) {
	const digits = value.replace(/\D/g, '').slice(0, 9);
	return [digits.slice(0, 2), digits.slice(2, 6), digits.slice(6)].filter(Boolean).join('-');
}
export const isStudentId = (value: string) => /^\d{2}-\d{4}-\d{3}$/.test(value);

/** Where the cursor belongs after formatting: behind the same number of digits as before. */
export function caretAfter(formatted: string, digitsBefore: number) {
	let seen = 0;
	for (let i = 0; i < formatted.length; i++) {
		if (seen === digitsBefore) return i;
		if (formatted[i] !== '-') seen++;
	}
	return formatted.length;
}
