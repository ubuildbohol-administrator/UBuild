// Signs access tokens for the invented people in data.sql. Works only against the local stack, whose signing secret is public.
//   node load/tokens.mjs > load/tokens.txt
import { createHmac } from 'node:crypto';
import { execSync } from 'node:child_process';
const secret = /JWT_SECRET="?([^"\r\n]+)/.exec(execSync('supabase status -o env', { stdio: ['ignore', 'pipe', 'ignore'] }).toString())[1];
const ids = execSync(`docker exec supabase_db_ubuild psql -U postgres -Atc "select id from profiles where handle like 'load-%' limit 1000"`).toString().trim().split(/\s+/);
const encode = (value) => Buffer.from(JSON.stringify(value)).toString('base64url');
for (const sub of ids) {
	const body = `${encode({ alg: 'HS256', typ: 'JWT' })}.${encode({ sub, role: 'authenticated', aud: 'authenticated', iss: 'http://127.0.0.1:54321/auth/v1', exp: Math.floor(Date.now() / 1000) + 7200 })}`;
	console.log(`${body}.${createHmac('sha256', secret).update(body).digest('base64url')}`);
}
