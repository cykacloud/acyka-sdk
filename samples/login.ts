declare const clientId: string, clientSecret: string, code: string;
// show
import { authorizeUrl, exchangeCode, pkce } from '@acyka/api';

const redirectUri = 'https://example.com/callback';

// 1. before you send them: keep `verifier` and `state` in the session
const { verifier, challenge } = await pkce();
const state = crypto.randomUUID();
const url = authorizeUrl({
  clientId, redirectUri, challenge, state,
  scopes: ['profile', 'lists:read', 'lists:write', 'offline_access']
});

// 2. when they come back, and `state` is the one you kept
const tokens = await exchangeCode({ clientId, clientSecret, code, redirectUri, verifier });
// end
void url;
void tokens;
