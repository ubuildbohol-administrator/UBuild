import { describe, expect, it } from 'vitest';
import { device } from './device.ts';
import { week } from './format.ts';
import { imageProblem } from './images.ts';
import { waitFrom } from './server/code.ts';
import { safeNext } from './server/guard.ts';
import { forgive, tooMany } from './server/throttle.ts';
import { caretAfter, formatStudentId, isStudentId } from './student-id.ts';
import { youtubeId } from './youtube.ts';

describe('student ID', () => {
	it.each([
		['222124474', '22-2124-474'],
		['22-2124-474', '22-2124-474'],
		[' 22 2124 474 99', '22-2124-474'],
		['221', '22-1'],
		['22', '22'],
		['abc', '']
	])('formats %j', (input, output) => expect(formatStudentId(input)).toBe(output));
	it('accepts only the complete number', () => {
		expect(isStudentId('22-2124-474')).toBe(true);
		for (const bad of ['', '22-2124-47', '222124474', '22-2124-4745', 'aa-2124-474']) expect(isStudentId(bad)).toBe(false);
	});
	it('keeps the cursor behind the digit just typed', () => {
		expect(caretAfter('22-1', 3)).toBe(4);
		expect(caretAfter('22-2124-474', 1)).toBe(1);
	});
});

describe('YouTube links', () => {
	it.each(['https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=4s', 'https://youtu.be/dQw4w9WgXcQ?si=x', 'https://youtube.com/shorts/dQw4w9WgXcQ', 'https://m.youtube.com/watch?list=1&v=dQw4w9WgXcQ'])('reads %s', (url) =>
		expect(youtubeId(url)).toBe('dQw4w9WgXcQ')
	);
	it.each(['', 'dQw4w9WgXcQ', 'https://vimeo.com/1', 'https://youtube.com.evil.test/watch?v=dQw4w9WgXcQ', 'javascript:alert(1)', 'https://youtu.be/dQw4w9WgXc"', 'https://youtube.com/'])('refuses %j', (url) =>
		expect(youtubeId(url)).toBeNull()
	);
});

it('checks images before uploading', () => {
	expect(imageProblem({ type: 'image/png', size: 1000 })).toBeNull();
	expect(imageProblem({ type: 'image/svg+xml', size: 10 })).toMatch(/JPEG/);
	expect(imageProblem({ type: 'image/jpeg', size: 6_000_000 })).toMatch(/5 MB/);
});

it('names a week from Monday to Sunday, whatever the time zone of the machine', () => {
	expect(week('2026-12-21').replace(/\s/g, ' ')).toBe('Dec 21 – 27, 2026');
});

it('only sends people to pages on this site after signing in', () => {
	expect(safeNext('/projects/x')).toBe('/projects/x');
	for (const bad of [null, '', 'https://evil.test', '//evil.test', '/\\evil.test', 'javascript:alert(1)']) expect(safeNext(bad)).toBe('/dashboard');
});

it('slows down repeated attempts, then lets go', () => {
	for (let i = 0; i < 3; i++) expect(tooMany('a', 3, 0)).toBe(false);
	expect(tooMany('a', 3, 1)).toBe(true);
	expect(tooMany('b', 3, 1)).toBe(false);
	expect(tooMany('a', 3, 11 * 60_000)).toBe(false);
	forgive('a');
	expect(tooMany('a', 1, 11 * 60_000)).toBe(false);
});

it('devices are named from the user agent', () => {
	expect(device('Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36 Edg/140.0.0.0')).toEqual({ name: 'Edge on Windows', phone: false });
	expect(device('Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1')).toEqual({ name: 'Safari on iPhone', phone: true });
	expect(device('Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Mobile Safari/537.36')).toEqual({ name: 'Chrome on Android', phone: true });
	expect(device('node')).toEqual({ name: 'Unknown device', phone: false });
	expect(device(null).name).toBe('Unknown device');
});

it('the wait for another email is read from what Supabase answers', () => {
	expect(waitFrom('For security purposes, you can only request this after 42 seconds.')).toBe(42);
	expect(waitFrom('email rate limit exceeded')).toBe(0);
});
