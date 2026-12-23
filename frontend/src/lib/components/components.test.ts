import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Department, ProjectCard as Card } from '#lib/types.ts';
import { toasts } from '#lib/toast.svelte.ts';
import Collab from './Collab.svelte';
import ProjectCard from './ProjectCard.svelte';
import RatingStars from './RatingStars.svelte';
import StudentIdInput from './StudentIdInput.svelte';
import TagInput from './TagInput.svelte';
import VoteButton from './VoteButton.svelte';
import YouTubeEmbed from './YouTubeEmbed.svelte';

vi.mock('$app/env/public', () => ({ PUBLIC_API_URL: 'http://api.test' }));

const answer = (status: number, body: unknown) => Promise.resolve(Response.json(body, { status }));
const fetchMock = vi.fn();
beforeEach(() => vi.stubGlobal('fetch', fetchMock));
afterEach(() => {
	fetchMock.mockReset();
	toasts.length = 0;
});

describe('VoteButton', () => {
	const props = { projectId: 'p1', voted: false, votes: 4, weekVotes: 1 };

	it('counts at once, then shows what the server says', async () => {
		let finish = (_: Response) => {};
		fetchMock.mockReturnValue(new Promise((resolve) => (finish = resolve)));
		render(VoteButton, props);
		await fireEvent.click(screen.getByRole('button', { name: /Upvote/ }));
		expect(screen.getByRole('button', { name: /Upvoted/ }).getAttribute('aria-pressed')).toBe('true');
		screen.getByText('5 votes in total, 2 this week');
		expect(fetchMock.mock.calls[0]![0]).toBe('/api/projects/p1/vote');
		expect(fetchMock.mock.calls[0]![1].method).toBe('PUT');
		finish(Response.json({ data: { voted: true, votes: 9, week_votes: 3 } }));
		await screen.findByText('9 votes in total, 3 this week');
	});
	it('puts the old count back when the vote is refused', async () => {
		fetchMock.mockReturnValue(answer(403, { error: { code: 'own_project', message: 'You cannot do this on a project you are part of.' } }));
		render(VoteButton, props);
		await fireEvent.click(screen.getByRole('button'));
		await waitFor(() => screen.getByText('4 votes in total, 1 this week'));
		expect(toasts[0]?.text).toMatch(/part of/);
	});
	it('explains why voting is closed', () => {
		render(VoteButton, { ...props, blocked: 'You are part of this project.' });
		expect((screen.getByRole('button') as HTMLButtonElement).disabled).toBe(true);
		screen.getByText('You are part of this project.');
	});
});

it('StudentIdInput adds hyphens while typing and after pasting', async () => {
	render(StudentIdInput, { 'aria-label': 'Student ID' });
	const input = screen.getByLabelText('Student ID') as HTMLInputElement;
	await fireEvent.input(input, { target: { value: '2221' } });
	expect(input.value).toBe('22-21');
	await fireEvent.input(input, { target: { value: '22 2124 474 00' } });
	expect(input.value).toBe('22-2124-474');
});

it('TagInput drops repeats and stops at eight', async () => {
	render(TagInput, { tags: ['Rust'] });
	const input = screen.getByLabelText(/Tags/);
	await fireEvent.input(input, { target: { value: 'rust, a, b, c, d, e, f, g, h, i' } });
	expect(screen.getAllByRole('button').map((b) => b.textContent)).toHaveLength(8);
	expect(screen.queryByLabelText(/Tags/)).toBeNull();
});

it('YouTubeEmbed loads the player only after a click', async () => {
	const { container } = render(YouTubeEmbed, { id: 'dQw4w9WgXcQ', title: 'Demo' });
	expect(container.querySelector('iframe')).toBeNull();
	await fireEvent.click(screen.getByRole('button', { name: /Play video/ }));
	const src = container.querySelector('iframe')!.src;
	expect(src).toMatch(/^https:\/\/www\.youtube-nocookie\.com\/embed\/dQw4w9WgXcQ/);
	expect(src).not.toMatch(/autoplay/);
});

it('RatingStars says so when nobody rated yet', () => {
	render(RatingStars, { rating: null });
	screen.getByText('No ratings yet');
});

it('Collab opens the list of everyone on the project, and is absent for one person', async () => {
	const department: Department = { id: 'd', name: 'Computer Engineering', abbr: 'CPE', slug: 'cpe', color: '#1f3fae', icon: 'cpu' };
	const member = (handle: string, name: string, role_title: string) => ({
		role_title, person: { id: handle, handle, name, department, affiliation: 'student', verified: true, pioneer: false, ceo: false, avatar: null }
	});
	const ana = member('ana', 'Ana Sample', 'Project lead');
	const { rerender } = render(Collab, { team: [ana], title: 'Demo' });
	expect(screen.queryByRole('button')).toBeNull();
	await rerender({ team: [ana, member('ben', 'Ben Sample', 'Firmware')], title: 'Demo' });
	await fireEvent.click(screen.getByRole('button', { name: 'Collaboration of 2 people. See who worked on Demo' }));
	await screen.findByRole('dialog', { name: 'Collaborators' });
	screen.getByText('Project lead');
	screen.getByText('Firmware');
	expect(screen.getByRole('link', { name: 'Profile of Ben Sample' }).getAttribute('href')).toBe('/u/ben');
});

it('ProjectCard leads to the project and its creator, and works without a logo, cover, rating or team', () => {
	const department: Department = { id: 'd', name: 'Computer Engineering', abbr: 'CPE', slug: 'cpe', color: '#1f3fae', icon: 'cpu' };
	const project = {
		id: 'p', slug: 'demo', title: 'Demo', short_description: 'Short', department, category: { name: 'IoT', slug: 'iot' }, logo: null, cover: null, rating: null, review_count: 0, votes: 1, team_size: 1, team: [],
		dev_status: 'concept', project_type: 'individual', published_at: '2026-12-22T00:00:00Z',
		creator: { id: 'u', handle: 'ana', name: 'Ana Sample', department, affiliation: 'student', verified: true, pioneer: false, ceo: false, avatar: null }
	} satisfies Card;
	render(ProjectCard, { project });
	expect(screen.getAllByRole('link').map((a) => a.getAttribute('href'))).toEqual(['/projects/demo', '/u/ana']);
	screen.getByRole('img', { name: 'Verified' });
	screen.getByText('vote');
	screen.getByText('Computer Engineering');
});
