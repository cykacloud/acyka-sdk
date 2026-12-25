import type { Acyka } from '@acyka/api';
declare const acyka: Acyka;
// show
for await (const anime of acyka.catalogAll({ genres: ['Drama'], minScore: 8 })) {
  console.log(anime.name);
}

// or a page by hand: `next` goes back as `after`
const page = await acyka.catalog({ genres: ['Drama'], first: 20 });
const more = page.next && (await acyka.catalog({ genres: ['Drama'], first: 20, after: page.next }));
// end
void more;
