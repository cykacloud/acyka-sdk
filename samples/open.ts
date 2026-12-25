// show
import { Acyka } from '@acyka/api';

const acyka = new Acyka();
const anime = await acyka.anime({ shikimoriId: 52991 });
console.log(anime.name, anime.episodes);
// end
