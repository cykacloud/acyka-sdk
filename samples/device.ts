declare const clientId: string;
// show
import { Acyka, awaitDevice, startDevice } from '@acyka/api';

const started = await startDevice({ clientId, scopes: ['profile', 'lists:read'] });
console.log(`open ${started.verification_uri} and type ${started.user_code}`);

const tokens = await awaitDevice({
  clientId, deviceCode: started.device_code, interval: started.interval
});
const theirs = new Acyka({ clientId, tokens });
// end
void theirs;
