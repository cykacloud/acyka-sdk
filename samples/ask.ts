import type { Acyka } from '@acyka/api';
declare const acyka: Acyka;
// show
const data = await acyka.ask<{ anime: { name: string; episodes: number | null } | null }>(
  `query Watch($id: Int!) { anime(shikimoriId: $id) { name(lang: EN) episodes } }`,
  { id: 52991 }
);
// end
void data;
