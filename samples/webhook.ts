// show
import { BadSignature, verify } from '@acyka/api';

export async function POST(request: Request): Promise<Response> {
  try {
    const delivery = await verify({
      body: await request.text(), // as it came, before any parsing
      signature: request.headers.get('x-acyka-signature'),
      secret: process.env.ACYKA_WEBHOOK_SECRET!
    });
    if (delivery.type === 'episode.aired') {
      console.log('episode', delivery.data.episode, 'of', delivery.data.shikimoriId);
    }
    return new Response(null, { status: 204 });
  } catch (err) {
    if (err instanceof BadSignature) return new Response(null, { status: 400 });
    throw err;
  }
}
// end
