// show
import { Acyka } from '@acyka/api';

const acyka = new Acyka({
  clientId: process.env.ACYKA_ID!,
  clientSecret: process.env.ACYKA_SECRET!
});

const anime = await acyka.anime({ shikimoriId: 52991 });
console.log(anime.name, anime.year, anime.score.value);
// end
