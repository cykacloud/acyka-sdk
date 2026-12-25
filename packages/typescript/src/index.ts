/**
 * `@acyka/api`: the Acyka API for TypeScript and JavaScript.
 *
 * ```ts
 * import { Acyka } from '@acyka/api';
 *
 * // your application by itself: the catalogue and public profiles
 * const acyka = new Acyka({ clientId, clientSecret });
 *
 * const anime = await acyka.anime({ shikimoriId: 52991 });
 * for await (const found of acyka.catalogAll({ genres: ['Drama'], minScore: 8 })) console.log(found.name);
 *
 * // a person who signed in, with a token that renews itself
 * const theirs = new Acyka({ clientId, clientSecret, tokens, onTokens: save });
 * await theirs.setStatus({ animeId: anime.id, status: 'WATCHING' });
 * ```
 *
 * The methods are generated from the public schema and called what it calls
 * them. `acyka.ask` sends a question of your own. The rest is written by hand:
 * the token that renews itself, the waiting the server asks for, the walk through
 * the pages, and one error type to a refusal.
 */

import { Anonymous, AppOnly, BearerToken, UserToken, type Auth, type Endpoints, type Held, type Keeper, type Tokens } from './auth.js';
import { Core, type Options } from './core.js';
import { Methods } from './generated/methods.js';
import type { Scope } from './generated/types.js';

/** Who is asking. One of the five. */
export type Credentials =
	/**
	 * Your application by itself: a bot, a script, anything with no person in it.
	 * It can hold `catalog:read` and `people:read`; the rest is about somebody.
	 */
	| { clientId: string; clientSecret: string; scopes?: Scope[]; tokens?: undefined }
	/**
	 * A person who signed in. The token is renewed when it runs out, and
	 * `onTokens` is told: **store what it is handed**, because the refresh token
	 * changes each time and an old one signs the person out.
	 */
	| { clientId: string; clientSecret?: string; tokens: Tokens | Held; onTokens?: Keeper }
	/** A token you got some other way. When it runs out, it has run out. */
	| { token: string }
	/** Your own way to hold a token. */
	| { auth: Auth }
	/** Nobody: the catalogue and public profiles, 60 questions a minute from one address. */
	| { clientId?: undefined; token?: undefined; tokens?: undefined; auth?: undefined };

function holder(who: Credentials, endpoints?: Endpoints): Auth {
	if ('auth' in who && who.auth) return who.auth;
	// by the name and not by the value: a key that was forgotten is a refusal, not a stranger
	if ('token' in who) return new BearerToken(who.token ?? '');
	if (!('clientId' in who)) return new Anonymous();
	if (who.tokens) return new UserToken(who, who.tokens, who.onTokens, endpoints);
	return new AppOnly(who as { clientId: string; clientSecret: string; scopes?: Scope[] }, endpoints);
}

export class Acyka extends Methods {
	readonly auth: Auth;

	constructor(options: Credentials & Options & { endpoints?: Endpoints } = {}) {
		const auth = holder(options, options.endpoints);
		super(new Core(auth, options));
		this.auth = auth;
	}

	/**
	 * A question of your own: any GraphQL the schema allows, answered with its
	 * whole `data`. An answer with an error in it is raised, not returned.
	 */
	ask<T = Record<string, unknown>>(text: string, variables?: Record<string, unknown>): Promise<T> {
		// anything that mentions a mutation is taken for one, and not sent twice
		return this.core.ask<T>({ name: 'ask', text, at: [], change: text.includes('mutation') }, variables);
	}
}

export * from './generated/types.js';
export {
	ACYKA,
	NATIVE,
	Anonymous,
	AppOnly,
	BearerToken,
	UserToken,
	authorizeUrl,
	awaitDevice,
	exchangeCode,
	pkce,
	startDevice,
	type Auth,
	type DeviceStart,
	type Endpoints,
	type Held,
	type Keeper,
	type Pkce,
	type Tokens
} from './auth.js';
export { Core, type Options, type Pace, type Question } from './core.js';
export {
	AcykaError,
	Invalid,
	MissingScope,
	NotAllowed,
	NotFound,
	RateLimited,
	ServerError,
	Unauthenticated,
	Unreachable,
	type Code,
	type Detail
} from './errors.js';
export { BadSignature, verify, type Delivery } from './webhooks.js';
