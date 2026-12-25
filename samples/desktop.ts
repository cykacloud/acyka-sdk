declare const clientId: string, hasAcyka: boolean;
// show
import { authorizeUrl, NATIVE, pkce } from '@acyka/api';

// your program listens here, and the console has the same address, port and all
const redirectUri = 'http://127.0.0.1:8400/callback';

const { verifier, challenge } = await pkce();
const state = crypto.randomUUID();
const asked = { clientId, redirectUri, challenge, state, scopes: ['profile' as const, 'lists:read' as const] };

// the app where there is one, a browser where there is not
const url = hasAcyka ? authorizeUrl(asked, NATIVE) : authorizeUrl(asked);
// end
void url;
void verifier;
