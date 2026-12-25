import { Acyka, type Tokens } from '@acyka/api';
declare const clientId: string, clientSecret: string, tokens: Tokens;
// show
// {held}
const me = new Acyka({ clientId, clientSecret, tokens });

const { nodes } = await me.viewerAnime({ status: 'WATCHING' });

// {pressed}
for (const { anime, episode } of nodes.slice(0, 1)) {
  await me.setProgress({ animeId: anime.id, episode: episode + 1 });
}
// end
