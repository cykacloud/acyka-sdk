/**
 * The half of the client a document cannot generate, and therefore the half
 * worth testing: waiting the right amount, retrying the right things, and
 * refreshing exactly once.
 */
import { describe, expect, test } from 'bun:test';
import { Core, type Question } from '../src/core';
import { Acyka } from '../src';
import { BearerToken, UserToken, type Auth, type Held } from '../src/auth';
import { Invalid, MissingScope, NotAllowed, NotFound, RateLimited, ServerError, Unauthenticated, Unreachable } from '../src/errors';

const genres: Question = { name: 'genres', at: ['genres'], text: '{genres}' };
const cast: Question = { name: 'animeCharacters', at: ['anime', 'characters'], text: 'query{anime}' };
const entry: Question = { name: 'viewerEntry', at: ['viewer', 'anime'], maybe: true, text: 'query{viewer}' };
const post: Question = { name: 'createPost', at: ['createPost'], change: true, text: 'mutation{createPost}' };

/** A `fetch` that answers a scripted list, and remembers what it was asked. */
function scripted(answers: Response[]) {
	const asked: { url: string; init?: RequestInit }[] = [];
	const send = (async (url: string | URL | Request, init?: RequestInit) => {
		asked.push({ url: String(url), init });
		const next = answers.shift();
		if (!next) throw new Error('the script ran out of answers');
		return next;
	}) as unknown as typeof fetch;
	return { send, asked };
}

const json = (status: number, body: unknown, headers: Record<string, string> = {}) =>
	new Response(JSON.stringify(body), {
		status,
		headers: { 'content-type': 'application/json', ...headers }
	});

const core = (answers: Response[], options = {}) => {
	const { send, asked } = scripted(answers);
	return {
		core: new Core(new BearerToken('acya_test'), { fetch: send, retries: 3, ...options }),
		asked
	};
};

const sent = (init: RequestInit | undefined) => JSON.parse(String(init!.body)) as { query: string; variables: object };

/** What the API says when it will not, with the status it goes out under. */
const no = (status: number, code: string, more: object = {}, headers = {}) =>
	json(status, { errors: [{ message: 'A sentence about it.', extensions: { code, docs: `https://acyka.dev/en/api/errors#${code}`, ...more } }] }, headers);

describe('one question', () => {
	test('is posted to the graph, with the token', async () => {
		const { core: c, asked } = core([json(200, { data: { genres: ['Drama'] } })]);
		expect(await c.ask<string[]>(genres, {})).toEqual(['Drama']);

		expect(asked[0]!.url).toBe('https://public-api.acyka.dev/graphql');
		expect(asked[0]!.init!.method).toBe('POST');
		expect((asked[0]!.init!.headers as Record<string, string>).authorization).toBe('Bearer acya_test');
		expect(sent(asked[0]!.init).query).toBe('{genres}');
	});

	test('with no keys goes without a token, and a refusal is not asked about twice', async () => {
		const { send, asked } = scripted([json(200, { data: { genres: ['Drama'] } }), no(401, 'UNAUTHENTICATED')]);
		const acyka = new Acyka({ fetch: send });
		expect(await acyka.genres()).toEqual(['Drama']);
		expect(asked[0]!.init!.headers).not.toHaveProperty('authorization');
		await expect(acyka.viewer()).rejects.toBeInstanceOf(Unauthenticated);
		expect(asked).toHaveLength(2);
	});

	test('a key that was forgotten is not a stranger', () => {
		expect(new Acyka({ clientId: undefined as unknown as string, clientSecret: '' }).auth.scopes()).toEqual([]);
	});

	test('leaves out a variable that was not given, and sends one that is zero or null', async () => {
		const { core: c, asked } = core([json(200, { data: { genres: [] } })]);
		await c.ask(genres, { lang: undefined, first: 0, score: null });
		// left out, the server uses its own default; `null` takes a score back
		expect(sent(asked[0]!.init).variables).toEqual({ first: 0, score: null });
	});

	test('the answer comes out of its wrapping', async () => {
		const page = { nodes: [{ main: true }], next: 'abc' };
		const { core: c } = core([json(200, { data: { anime: { characters: page } } })]);
		expect(await c.ask<unknown>(cast)).toEqual(page);
	});

	test('nothing is an answer only where it may be', async () => {
		const { core: c } = core([json(200, { data: { viewer: { anime: null } } })]);
		expect(await c.ask<unknown>(entry)).toBeNull();
	});
});

describe('a refusal becomes a type', () => {
	const cases: [number, string, unknown][] = [
		[400, 'BAD_QUERY', Invalid],
		[400, 'TOO_EXPENSIVE', Invalid],
		[401, 'UNAUTHENTICATED', Unauthenticated],
		[403, 'NOT_ALLOWED', NotAllowed],
		[403, 'MISSING_SCOPE', MissingScope],
		[404, 'NOT_FOUND', NotFound],
		[500, 'INTERNAL', ServerError]
	];

	for (const [status, code, kind] of cases) {
		test(code, async () => {
			const { core: c } = core([no(status, code)], { retries: 0 });
			const err = await c.ask(genres)
				.then(() => null)
				.catch((e) => e);
			expect(err).toBeInstanceOf(kind as never);
			// a word to switch on, a sentence to read, and a page to go to
			expect(err.code).toBe(code);
			expect(err.message).toBe('A sentence about it.');
			expect(err.docs).toEndWith(code);
			expect(err.operation).toBe('genres');
		});
	}

	test('a missing permission says which', async () => {
		const { core: c } = core([no(403, 'MISSING_SCOPE', { scope: 'lists:write' })], { retries: 0 });
		const err = await c.ask(genres).catch((e) => e);
		// whoever only cares that it was refused catches both
		expect(err).toBeInstanceOf(NotAllowed);
		expect(err.scope).toBe('lists:write');
	});

	test('an answer with no json still becomes the right type', async () => {
		// A proxy's own 502 is html, and a client that throws a SyntaxError there
		// tells its caller nothing about what happened.
		const { core: c } = core([new Response('<html>502</html>', { status: 502 })], { retries: 0 });
		const err = await c.ask(genres).catch((e) => e);
		expect(err).toBeInstanceOf(ServerError);
		expect(err.status).toBe(502);
	});
});

describe('a refusal inside an answer', () => {
	const answered = async (question: Question, body: unknown) => {
		const { core: c, asked } = core([json(200, body)], { retries: 0 });
		const err = await c.ask(question).catch((e) => e);
		expect(asked).toHaveLength(1);
		return err;
	};

	test('nothing of that name', async () => {
		expect(await answered(cast, { data: { anime: null } })).toBeInstanceOf(NotFound);
	});

	test('something that is there and not shown', async () => {
		const err = await answered(cast, { data: { anime: { characters: null } } });
		expect(err).toBeInstanceOf(NotAllowed);
		expect(err.detail.field).toBe('anime.characters');
	});

	test('a change that was refused says why in the word it carries', async () => {
		// over the wire it is a 200: the question was fine, the change was not
		const why = (code: string, more = {}) => ({
			data: { createPost: null },
			errors: [{ message: 'Because.', path: ['createPost'], extensions: { code, ...more } }]
		});
		expect(await answered(post, why('NOT_ALLOWED'))).toBeInstanceOf(NotAllowed);
		expect(await answered(post, why('UNAUTHENTICATED'))).toBeInstanceOf(Unauthenticated);
		expect(await answered(post, why('NOT_FOUND'))).toBeInstanceOf(NotFound);
		const invalid = await answered(post, why('INVALID', { field: 'text' }));
		expect(invalid).toBeInstanceOf(Invalid);
		expect(invalid.detail.field).toBe('text');
		const soon = await answered(post, why('RATE_LIMITED', { retryAfter: 12 }));
		expect(soon).toBeInstanceOf(RateLimited);
		expect(soon.retryAfter).toBe(12);
	});

	test('an error under a 200 with no word in it', async () => {
		// half of the answer is there, and handing it over as if it were all of it
		// would be a lie nobody can see
		const err = await answered(genres, { data: { genres: null }, errors: [{ message: 'a service is away' }] });
		expect(err).toBeInstanceOf(ServerError);
	});
});

describe('a change is not sent twice', () => {
	test('when nothing answered', async () => {
		let sends = 0;
		const send = (async () => {
			sends += 1;
			throw new Error('socket');
		}) as unknown as typeof fetch;
		const c = new Core(new BearerToken('acya_test'), { fetch: send, retries: 3 });
		// it may have been written, and nobody here can tell
		expect(await c.ask(post).catch((e) => e)).toBeInstanceOf(Unreachable);
		expect(sends).toBe(1);
	});

	test('nor after a 502, but it is after a 429, which did nothing', async () => {
		const { core: c, asked } = core([no(502, 'INTERNAL')]);
		expect(await c.ask(post).catch((e) => e)).toBeInstanceOf(ServerError);
		expect(asked).toHaveLength(1);

		const { core: d, asked: again } = core([
			no(429, 'RATE_LIMITED', {}, { 'retry-after': '1' }),
			json(200, { data: { createPost: { id: '7' } } })
		]);
		expect(await d.ask<unknown>(post)).toEqual({ id: '7' });
		expect(again).toHaveLength(2);
	});
});

describe('the pace the server sets', () => {
	test('a 429 waits exactly as long as Retry-After said, then succeeds', async () => {
		const { core: c, asked } = core([
			no(429, 'RATE_LIMITED', {}, { 'retry-after': '1', 'x-ratelimit-remaining': '0' }),
			json(200, { data: { genres: ['Drama'] } })
		]);
		const started = Date.now();
		const out = await c.ask<string[]>(genres);
		const took = Date.now() - started;

		expect(out).toHaveLength(1);
		expect(asked).toHaveLength(2);
		// The server's own number rather than a guess: too little and it is
		// refused again, too much and the client sleeps for nothing.
		expect(took).toBeGreaterThanOrEqual(900);
		expect(took).toBeLessThan(2500);
	});

	test('a wait past the ceiling is raised rather than slept through', async () => {
		// Sleeping a whole window inside one await looks exactly like a hang to
		// whoever is waiting on it, so past the ceiling the decision is theirs.
		const { core: c, asked } = core(
			[no(429, 'RATE_LIMITED', {}, { 'retry-after': '60' })],
			{ maxWait: 1000 }
		);
		const err = await c.ask(genres).catch((e) => e);
		expect(err).toBeInstanceOf(RateLimited);
		expect(err.retryAfter).toBe(60);
		expect(asked).toHaveLength(1);
	});

	test('the headers reach a caller that wants to watch its own budget', async () => {
		const seen: unknown[] = [];
		const { core: c } = core(
			[json(200, { data: { genres: [] } }, { 'x-ratelimit-limit': '60', 'x-ratelimit-remaining': '58', 'x-ratelimit-reset': '31', 'x-query-cost': '12' })],
			{ onPace: (p: unknown) => seen.push(p) }
		);
		await c.ask(genres);
		expect(seen).toEqual([{ limit: 60, remaining: 58, reset: 31, cost: 12 }]);
	});

	test('a refusal on its merits is not retried', async () => {
		const { core: c, asked } = core([no(400, 'TOO_EXPENSIVE', { cost: 20201 })]);
		await c.ask(genres).catch(() => null);
		expect(asked).toHaveLength(1);
	});
});

describe('a token that expires mid-flight', () => {
	/** An auth that hands out a new token every time it is asked afresh. */
	function renewing(): Auth & { refreshes: number } {
		let n = 0;
		return {
			refreshes: 0,
			async fresh() {
				return `acya_${n}`;
			},
			forget() {
				n += 1;
				(this as { refreshes: number }).refreshes += 1;
			},
			scopes: () => []
		};
	}

	test('is refreshed once and retried once', async () => {
		const auth = renewing();
		const { send, asked } = scripted([
			no(401, 'UNAUTHENTICATED'),
			json(200, { data: { genres: [] } })
		]);
		const c = new Core(auth, { fetch: send, retries: 0 });

		await c.ask(genres);

		expect(auth.refreshes).toBe(1);
		expect(asked).toHaveLength(2);
		expect((asked[0]!.init!.headers as Record<string, string>).authorization).toBe('Bearer acya_0');
		expect((asked[1]!.init!.headers as Record<string, string>).authorization).toBe('Bearer acya_1');
	});

	test('and a second 401 is raised rather than refreshed again', async () => {
		// The credential is wrong rather than stale; refreshing produces the same
		// one and the loop would never end.
		const auth = renewing();
		const { send, asked } = scripted([
			no(401, 'UNAUTHENTICATED'),
			no(401, 'UNAUTHENTICATED')
		]);
		const c = new Core(auth, { fetch: send, retries: 0 });

		const err = await c.ask(genres).catch((e) => e);
		expect(err).toBeInstanceOf(Unauthenticated);
		expect(auth.refreshes).toBe(1);
		expect(asked).toHaveLength(2);
	});

	test('a person stays signed in: what renews the token is not thrown away with it', async () => {
		const kept: Held[] = [];
		const answers = [{ access_token: 'acya_1', token_type: 'Bearer', expires_in: 3600, scope: 'profile', refresh_token: 'acyr_1' }];
		const real = globalThis.fetch;
		const forms: string[] = [];
		globalThis.fetch = (async (_: unknown, init: RequestInit) => {
			forms.push(String(init.body));
			return Response.json(answers.shift());
		}) as unknown as typeof fetch;
		try {
			const auth = new UserToken(
				{ clientId: 'acy_app' },
				{ access_token: 'acya_0', token_type: 'Bearer', expires_in: 3600, scope: 'profile', refresh_token: 'acyr_0' },
				(tokens) => void kept.push(tokens)
			);
			const { send, asked } = scripted([no(401, 'UNAUTHENTICATED'), json(200, { data: { genres: [] } })]);
			await new Core(auth, { fetch: send, retries: 0 }).ask(genres);

			expect(forms).toEqual(['grant_type=refresh_token&refresh_token=acyr_0&client_id=acy_app']);
			expect((asked[1]!.init!.headers as Record<string, string>).authorization).toBe('Bearer acya_1');
			expect(kept.map((t) => t.refresh_token)).toEqual(['acyr_1']);
		} finally {
			globalThis.fetch = real;
		}
	});
});
