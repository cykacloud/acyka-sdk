import { Acyka, type Tokens } from '@acyka/api';
declare const clientId: string, clientSecret: string, tokens: Tokens;
declare function save(tokens: Tokens): Promise<void>;
// show
const theirs = new Acyka({ clientId, clientSecret, tokens, onTokens: save });

const me = await theirs.viewer();
const anime = await theirs.anime({ shikimoriId: 52991 });

await theirs.setStatus({ animeId: anime.id, status: 'WATCHING' });
await theirs.setProgress({ animeId: anime.id, episode: 4 });
await theirs.rate({ animeId: anime.id, score: 9 });
// end
void me;
