// k6 load test of the Rust API. See docs/PERFORMANCE.md for how to run it.
// Each virtual visitor gets an address of their own, the way the SvelteKit server passes them on.
import http from 'k6/http';
import { check } from 'k6';
import { Trend } from 'k6/metrics';

const API = __ENV.API || 'http://api:8080';
const VUS = Number(__ENV.VUS || 50);
const TIME = __ENV.TIME || '20s';
const people = open('./tokens.txt').trim().split('\n');
const per = Object.fromEntries(['home', 'discover', 'search', 'leaderboard', 'project', 'comments', 'me_project', 'vote'].map((n) => [n, new Trend(`t_${n}`, true)]));

const only = __ENV.ONLY;
const scenarios = {
	public: { executor: 'constant-vus', vus: VUS, duration: TIME, exec: 'visitor' },
	members: { executor: 'constant-vus', vus: VUS, duration: TIME, exec: 'member' }
};
export const options = {
	scenarios: only ? { [only]: scenarios[only] } : scenarios,
	summaryTrendStats: ['med', 'p(95)', 'p(99)', 'max'],
	thresholds: { checks: ['rate>0.999'], http_req_failed: ['rate<0.001'] }
};
const pick = (n) => Math.floor(Math.random() * n);
function call(name, method, path, headers = {}) {
	// A fresh address per request keeps the per-visitor limit out of the measurement.
	const address = `10.${pick(250)}.${pick(250)}.${pick(250)}`;
	const r = http.request(method, `${API}/v1${path}`, null, { headers: { 'accept-encoding': 'gzip', 'x-ubuild-proxy-secret': __ENV.PROXY_SECRET, 'x-ubuild-client-ip': address, ...headers }, tags: { name } });
	per[name].add(r.timings.duration);
	// Now and then someone picks their own project, and 403 is the right answer.
	check(r, { ok: (x) => x.status === 200 || (name === 'vote' && x.status === 403 && x.json('error.code') === 'own_project') });
}
const words = ['solar', 'water', 'rice', 'bamboo', 'smart', 'campus', 'robot', 'sensor', 'flood', 'market', 'soil', 'bridge', 'drone', 'energy'];

export function visitor() {
	call('home', 'GET', '/home');
	call('discover', 'GET', `/projects?page=${1 + pick(100)}&sort=${['trending', 'votes', 'rating', 'newest'][pick(4)]}`);
	call('search', 'GET', `/projects?q=${words[pick(words.length)]}%20${words[pick(words.length)]}`);
	call('leaderboard', 'GET', `/leaderboard?period=${['week', 'month', 'all'][pick(3)]}`);
	const n = 1 + pick(3000);
	call('project', 'GET', `/projects/load-${n}`);
	const [id] = (__ENV.IDS || '').split(',').slice(pick(40));
	call('comments', 'GET', `/projects/${id}/comments`);
}
/** Votes are writes: every one reaches the database and updates its counter in one transaction. */
export function member() {
	const headers = { authorization: `Bearer ${people[pick(people.length)]}` };
	call('me_project', 'GET', `/projects/load-${1 + pick(3000)}`, headers);
	const ids = __ENV.IDS.split(',');
	call('vote', 'PUT', `/projects/${ids[pick(ids.length)]}/vote`, headers);
}
