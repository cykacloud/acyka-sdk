declare const clientId: string, clientSecret: string, secret: string, chat: string;
declare const bot: { send(chat: string, text: string, photo: string | null): Promise<void> };
// show
import { Acyka, verify } from '@acyka/api';

const acyka = new Acyka({ clientId, clientSecret });

// {tells}
export async function POST(request: Request) {
  const { type, data } = await verify({
    body: await request.text(),
    signature: request.headers.get('x-acyka-signature'),
    secret
  });
  if (type === 'episode.aired') {
    const anime = await acyka.anime({ shikimoriId: data.shikimoriId });
    await bot.send(chat, `${anime.name}, ${data.episode}`, anime.poster);
  }
  return new Response();
}
// end
