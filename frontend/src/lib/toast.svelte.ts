type Toast = { id: number; text: string; tone: 'success' | 'error' };

let next = 0;
export const toasts = $state<Toast[]>([]);

export function dismiss(id: number) {
	const index = toasts.findIndex((t) => t.id === id);
	if (index >= 0) toasts.splice(index, 1);
}
export function toast(text: string, tone: Toast['tone'] = 'success') {
	const id = ++next;
	toasts.push({ id, text, tone });
	setTimeout(() => dismiss(id), tone === 'error' ? 8000 : 4500);
}
