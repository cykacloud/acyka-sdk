/**
 * One type per refusal, out of the closed list the server keeps.
 *
 * Every refusal is a sentence somebody can read and a word a program can switch
 * on: `This token cannot read lists.` and `MISSING_SCOPE`. Catch the class you
 * can do something about; show or log the sentence; follow `docs` when neither is
 * enough.
 */

/** The words a refusal can carry. The list only grows, so leave a branch for the rest. */
export type Code =
	| 'UNAUTHENTICATED'
	| 'MISSING_SCOPE'
	| 'NOT_ALLOWED'
	| 'NOT_FOUND'
	| 'INVALID'
	| 'BAD_QUERY'
	| 'TOO_EXPENSIVE'
	| 'RATE_LIMITED'
	| 'INTERNAL'
	/** nothing answered at all */
	| 'UNREACHABLE'
	| (string & {});

/** What came with a refusal besides its sentence: the scope, the field, the seconds. */
export type Detail = {
	code?: Code;
	/** the permission that was missing */
	scope?: string;
	/** the argument that was wrong, or the field that needs the permission */
	field?: string;
	/** the page that explains it */
	docs?: string;
	[key: string]: unknown;
};

export class AcykaError extends Error {
	readonly code: Code;
	/** the HTTP status that goes with it, 0 when nothing answered */
	readonly status: number;
	readonly detail: Detail;
	/** the method that was refused, for a log that has to be read six months later */
	readonly operation: string;

	constructor(status: number, message: string, detail: Detail, operation: string) {
		super(message);
		this.name = new.target.name;
		this.status = status;
		this.code = detail.code ?? '';
		this.detail = detail;
		this.operation = operation;
	}

	/** The page on acyka.dev that explains this refusal. */
	get docs(): string | undefined {
		return this.detail.docs;
	}
}

/** No token, one that has expired, or one whose application was switched off. */
export class Unauthenticated extends AcykaError {}

/** The person may not do this, or keeps what was asked for to themselves. */
export class NotAllowed extends AcykaError {}

/**
 * The token is good and does not carry what this needs.
 *
 * **Refreshing will not help**: the new token carries the same permissions. Ask
 * the person again, with `scope` added.
 */
export class MissingScope extends NotAllowed {
	get scope(): string | undefined {
		return this.detail.scope;
	}
}

/** There is nothing there, or there is and it is not for whoever is asking. */
export class NotFound extends AcykaError {}

/** The question is wrong or costs too much, or one of its values is wrong: `detail.field` says which. */
export class Invalid extends AcykaError {}

/**
 * The minute is spent. The client waits by itself, so this arrives only when the
 * retries have run out or the wait is longer than `maxWait`.
 */
export class RateLimited extends AcykaError {
	/** seconds until it is worth asking again */
	readonly retryAfter: number;

	constructor(status: number, message: string, detail: Detail, operation: string, retryAfter: number) {
		super(status, message, detail, operation);
		this.retryAfter = retryAfter;
	}
}

/** Something broke on our side, or in front of it. */
export class ServerError extends AcykaError {}

/** Nothing answered: a socket, a timeout, a proxy. */
export class Unreachable extends AcykaError {
	constructor(operation: string, cause: unknown) {
		super(0, 'The API did not answer.', { code: 'UNREACHABLE' }, operation);
		this.cause = cause;
	}
}

/** The status each word goes out under. */
const STATUS: Record<string, number> = {
	UNAUTHENTICATED: 401,
	MISSING_SCOPE: 403,
	NOT_ALLOWED: 403,
	NOT_FOUND: 404,
	INVALID: 400,
	BAD_QUERY: 400,
	TOO_EXPENSIVE: 400,
	RATE_LIMITED: 429,
	INTERNAL: 500
};

/** What a word stands for, and what the answer's own status does when there is no word. */
export const statusOf = (detail: Detail, http: number): number => STATUS[detail.code ?? ''] ?? (http >= 400 ? http : 502);

export function refusal(status: number, message: string, detail: Detail, operation: string, retryAfter = 0): AcykaError {
	switch (status) {
		case 400:
		case 422:
			return new Invalid(status, message, detail, operation);
		case 401:
			return new Unauthenticated(status, message, detail, operation);
		case 403:
			return new (detail.code === 'MISSING_SCOPE' ? MissingScope : NotAllowed)(status, message, detail, operation);
		case 404:
			return new NotFound(status, message, detail, operation);
		case 429:
			return new RateLimited(status, message, detail, operation, retryAfter);
		default:
			return new (status >= 500 ? ServerError : AcykaError)(status, message, detail, operation);
	}
}
