export const DEV_STATUS: Record<string, string> = {
	concept: 'Concept',
	in_development: 'In Development',
	prototype: 'Prototype',
	completed: 'Completed',
	deployed: 'Published or Deployed'
};
export const PROJECT_STATE: Record<string, string> = {
	draft: 'Draft',
	pending: 'Pending Review',
	pending_review: 'Pending Review',
	published: 'Published',
	rejected: 'Rejected',
	archived: 'Archived'
};
export const AFFILIATION: Record<string, string> = { student: 'Student', alumni: 'Alumni' };
export const VERIFICATION: Record<string, string> = { pending: 'Pending', verified: 'Verified', rejected: 'Rejected' };
export const ROLE: Record<string, string> = { member: 'Member', moderator: 'Moderator', administrator: 'Administrator' };
export const REPORT_REASONS: Record<string, string> = {
	spam: 'Spam or advertising',
	harassment: 'Harassment or hate',
	inappropriate: 'Inappropriate content',
	plagiarism: 'Copied without credit',
	privacy: 'Shares private information',
	other: 'Something else'
};

// One fixed time zone, so the server and every browser print the same date.
const timeZone = 'Asia/Manila';
const day = new Intl.DateTimeFormat('en-PH', { dateStyle: 'medium', timeZone });
const dayTime = new Intl.DateTimeFormat('en-PH', { dateStyle: 'medium', timeStyle: 'short', timeZone });
const number = new Intl.NumberFormat('en-PH');

export const date = (value: string) => day.format(new Date(value));
/** The number on a virtual ID, such as UBD-2026-00012. */
export const memberNo = (card: { number: number; student_id?: string | null; joined_at: string }) => card.student_id ? `UBD-${card.student_id}` : `UBD-${date(card.joined_at).slice(-4)}-${String(card.number).padStart(5, '0')}`;
export const dateTime = (value: string) => dayTime.format(new Date(value));
export const count = (value: number) => number.format(value);
export const plural = (n: number, one: string, many = `${one}s`) => `${count(n)} ${n === 1 ? one : many}`;

export function ago(value: string, now = Date.now()) {
	const minutes = Math.floor((now - new Date(value).getTime()) / 60_000);
	if (minutes < 1) return 'just now';
	if (minutes < 60) return `${plural(minutes, 'minute')} ago`;
	if (minutes < 1440) return `${plural(Math.floor(minutes / 60), 'hour')} ago`;
	if (minutes < 10_080) return `${plural(Math.floor(minutes / 1440), 'day')} ago`;
	return date(value);
}

/** Monday to Sunday of the week that starts on `monday` (YYYY-MM-DD). */
export function week(monday: string) {
	const start = new Date(`${monday}T00:00:00+08:00`);
	return day.formatRange(start, new Date(start.getTime() + 6 * 86_400_000));
}
