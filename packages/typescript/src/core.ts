/**
 * One question, and everything that happens around it.
 *
 * The generated methods are thin on purpose — they name a document and its
 * variables, and hand all of the interesting decisions to this file:
 *
 * - **waiting exactly as long as the server asked.** Every answer carries
 *   `X-RateLimit-Remaining` and `X-RateLimit-Reset`, and a 429 carries
 *   `Retry-After`. A client that reads them sleeps the right amount; one that
 *   guesses either hammers the door or sleeps for no reason. This reads them.
 * - **retrying only what is safe to retry.** A 429, and for a read a 5xx or a
 *   socket that never answered. A change is not sent twice when nobody can say
 *   whether the first one happened: that is how a post gets written twice.
 * - **refreshing once on a 401.** An access token lives an hour, so a
 *   long-running process will meet one expiring mid-request. It gets one retry
 *   with a fresh token; a second 401 is a real refusal and is raised.
 * - **taking the answer out of its wrapping.** A caller asked for an anime's
 *   characters, not for `data.anime.characters`.
 * - **turning a refusal into the right error type**, by the word it carries, or by
 *   the status when something in front of the API answered instead of it.
 */

import { refusal, statusOf, Unauthenticated, Unreachable, type Detail } from './errors.js';
import type { Auth } from './auth.js';

export type Pace = {
	/** what the ceiling is, per minute */
	limit?: number;
	/** how much of it is left */
	remaining?: number;
	/** seconds until the window turns */
	reset?: number;
	/** what the question cost, out of the 5000 one may */
	cost?: number;
};

export type Options = {
	/** where the API is; only a test needs to change this */
	url?: string;
	/** how long one request may take before it is abandoned, in ms */
	timeout?: number;
	/** how many times a retryable answer is retried. 0 turns it off entirely. */
	retries?: number;
	/**
	 * The longest this will ever sleep before giving up on a 429, in ms.
	 *
	 * Without a ceiling, a client that has spent its minute and asked for a
	 * hundred pages sleeps for the whole window inside one `await` — which looks
	 * exactly like a hang to whoever is waiting on it. Past this, the
	 * `RateLimited` is raised and the decision is the caller's.
	 */
	maxWait?: number;
	/** told after every answer, so a caller can watch its own budget */
	onPace?: (pace: Pace) => void;
	/** for tests, and for a runtime whose `fetch` is somewhere else */
	fetch?: typeof fetch;
	/** added to every request; `user-agent` is set for you and can be replaced */
	headers?: Record<string, string>;
};

/** One of the documents in `generated/documents.ts`, and how to read its answer. */
export type Question = {
	/** the operation's name, which is what an error says was asked */
	name: string;
	text: string;
	/** the way down from `data` to the answer */
	at: readonly string[];
	/** it changes something, so it is not sent again unless it was turned away */
	change?: boolean;
	/** no answer is an answer: `null` is handed over rather than raised */
	maybe?: boolean;
};

const DEFAULTS = {
	url: 'https://public-api.acyka.dev/graphql',
	timeout: 30_000,
	retries: 3,
	maxWait: 65_000
};

const sleep = (ms: number) => new Promise((done) => setTimeout(done, ms));

function number(value: string | null): number | undefined {
	if (value === null) return undefined;
	const n = Number(value);
	return Number.isFinite(n) ? n : undefined;
}

type Said = Record<string, unknown>;
const isObject = (value: unknown): value is Said => typeof value === 'object' && value !== null && !Array.isArray(value);

/** What a body says went wrong, or nothing if nothing did. */
function wrong(body: unknown): { message: string; detail: Detail } | undefined {
	const first = isObject(body) && Array.isArray(body.errors) ? body.errors[0] : undefined;
	if (!isObject(first)) return undefined;
	return { message: String(first.message ?? ''), detail: isObject(first.extensions) ? first.extensions : {} };
}

/** The answer, out of the wrapping it came in. */
function unwrap(question: Question, data: unknown): unknown {
	let here = data;
	for (const [depth, step] of question.at.entries()) {
		here = isObject(here) ? here[step] : undefined;
		if (here !== null && here !== undefined) continue;
		if (question.maybe) return null;
		// nothing of that name; or, further in, something that is there and is not
		// shown to whoever is asking
		throw depth === 0
			? refusal(404, 'There is nothing by that name, or it is not for you to see.', { code: 'NOT_FOUND' }, question.name)
			: refusal(403, 'They keep this to themselves.', { code: 'NOT_ALLOWED', field: question.at.slice(0, depth + 1).join('.') }, question.name);
	}
	return here;
}

export class Core {
	private readonly options: Required<Omit<Options, 'onPace' | 'fetch' | 'headers'>> &
		Pick<Options, 'onPace' | 'headers'>;
	private readonly send: typeof fetch;

	constructor(
		private readonly auth: Auth,
		options: Options = {}
	) {
		this.options = { ...DEFAULTS, ...options };
		this.send = options.fetch ?? globalThis.fetch.bind(globalThis);
	}

	async ask<T>(question: Question, variables: Record<string, unknown> = {}): Promise<T> {
		// `undefined` is left out by JSON; `null` and `0` and `false` are answers
		const body = JSON.stringify({ query: question.text, variables });
		// whether it may have happened already, and may not happen twice
		const again = !question.change;
		let refreshed = false;

		for (let attempt = 0; ; attempt++) {
			const token = await this.auth.fresh();

			let response: Response;
			try {
				response = await this.send(this.options.url, {
					method: 'POST',
					headers: {
						accept: 'application/json',
						'content-type': 'application/json',
						'user-agent': 'acyka-api-ts/1',
						...this.options.headers,
						...(token ? { authorization: `Bearer ${token}` } : {})
					},
					body,
					signal: AbortSignal.timeout(this.options.timeout)
				});
			} catch (cause) {
				// Nothing answered. Worth one more go for the same reason a 5xx is
				// — a dropped socket during a deploy is a gap, not a refusal —
				// and then it is the caller's problem.
				if (again && attempt < this.options.retries) {
					await sleep(Math.min(2 ** attempt * 250, 4000));
					continue;
				}
				throw new Unreachable(question.name, cause);
			}

			const pace: Pace = {
				limit: number(response.headers.get('x-ratelimit-limit')),
				remaining: number(response.headers.get('x-ratelimit-remaining')),
				reset: number(response.headers.get('x-ratelimit-reset')),
				cost: number(response.headers.get('x-query-cost'))
			};
			this.options.onPace?.(pace);

			// a proxy's own 502 is html, and a SyntaxError would say nothing of it
			const answered: unknown = await response.json().catch(() => undefined);
			const said = wrong(answered);
			if (response.ok && !said && isObject(answered)) return unwrap(question, answered.data) as T;

			const detail = said?.detail ?? {};
			const status = statusOf(detail, response.status);
			const message = said?.message || `The API answered with HTTP ${response.status}.`;

			// A token that expired mid-flight. One refresh and one retry: a second
			// 401 is the server saying the credential is wrong rather than stale,
			// and refreshing again would produce the same one.
			if (status === 401 && !refreshed) {
				refreshed = true;
				this.auth.forget();
				const next = await this.auth.fresh().catch(() => '');
				if (next) continue;
				throw new Unauthenticated(401, message, detail, question.name);
			}

			const asked = number(response.headers.get('retry-after')) ?? (typeof detail.retryAfter === 'number' ? detail.retryAfter : undefined);
			const retryAfter = asked ?? pace.reset ?? 0;
			if ((status === 429 || (again && status >= 500)) && attempt < this.options.retries) {
				// The server's own number, not a guess. `Retry-After` on a 429 is
				// the same value the limiter is holding, so this waits neither too
				// little (and is refused again) nor too much.
				const wait = status === 429 ? Math.max(1, retryAfter) * 1000 : Math.min(2 ** attempt * 250, 4000);
				if (wait <= this.options.maxWait) {
					await sleep(wait);
					continue;
				}
			}

			throw refusal(status, message, detail, question.name, retryAfter);
		}
	}
}
