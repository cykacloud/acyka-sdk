declare const clientId: string, clientSecret: string, redirectUri: string, state: string, code: string;
declare function redirect(url: string): void;
// show
import { Acyka, authorizeUrl, exchangeCode, pkce } from '@acyka/api';

// {go}
const { verifier, challenge } = await pkce();
redirect(authorizeUrl({
  clientId, redirectUri, state, challenge, scopes: ['openid', 'profile']
}));

// {came}
const tokens = await exchangeCode({
  clientId, clientSecret, redirectUri, code, verifier
});

// {who}
const me = await new Acyka({ clientId, clientSecret, tokens }).viewer();
console.log(me.nickname);
// end
