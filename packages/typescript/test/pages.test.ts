/**
 * The paginator, which is generated — and is exactly the loop everybody writes
 * by hand and somebody gets wrong at the last page.
 */
import { describe, expect, test } from 'bun:test';
import { Acyka } from '../src';

/** A `fetch` that serves one long list a page at a time, from a real cursor. */
function shelf(count: number) {
	const asked: Record<string, unknown>[] = [];
	const send = (async (_: unknown, init: RequestInit) => {
		const { variables } = JSON.parse(String(init.body));
		asked.push(variables);
		const from = Number(variables.after ?? 0);
		const to = Math.min(from + variables.first, count);
		const nodes = Array.from({ length: to - from }, (_, i) => ({ id: String(from + i + 1) }));
		const data = { catalog: { nodes, next: to < count ? String(to) : null } };
		return Response.json({ data });
	}) as unknown as typeof fetch;
	return { acyka: new Acyka({ token: 'acya_test', fetch: send }), asked };
}

describe('paging through a list', () => {
	test('walks every row and stops where the server says it ends', async () => {
		const { acyka, asked } = shelf(20);
		const seen: string[] = [];
		for await (const anime of acyka.catalogAll({ first: 10 })) seen.push(anime.id);

		expect(seen).toEqual(Array.from({ length: 20 }, (_, i) => String(i + 1)));
		// two full pages and no third: a full last page is not a reason to ask again
		expect(asked.map((v) => v.after)).toEqual([undefined, '10']);
	});

	test('an empty list asks once and yields nothing', async () => {
		const { acyka, asked } = shelf(0);
		for await (const _ of acyka.catalogAll()) throw new Error('yielded a row');
		expect(asked).toHaveLength(1);
	});

	test('and the filter travels with every page', async () => {
		const { acyka, asked } = shelf(3);
		for await (const _ of acyka.catalogAll({ genres: ['Drama'], lang: 'RU', first: 2 }));
		expect(asked).toHaveLength(2);
		for (const variables of asked) expect(variables).toMatchObject({ genres: ['Drama'], lang: 'RU' });
	});

	test('a question of your own comes back whole', async () => {
		const { acyka } = shelf(1);
		const data = await acyka.ask<{ catalog: { nodes: { id: string }[] } }>('query($first: Int) { catalog(first: $first) { nodes { id } } }', { first: 1 });
		expect(data.catalog.nodes[0]!.id).toBe('1');
	});
});
