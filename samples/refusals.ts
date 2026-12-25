import type { Acyka } from '@acyka/api';
declare const theirs: Acyka;
// show
import { AcykaError, MissingScope, NotFound } from '@acyka/api';

try {
  await theirs.list({ code: 'abc' });
} catch (err) {
  if (err instanceof NotFound) {
    console.log('no such list, or it is not theirs to see');
  } else if (err instanceof MissingScope) {
    console.log('ask them again, with', err.scope);
  } else if (err instanceof AcykaError) {
    console.log(err.code, err.message, err.docs);
  } else throw err;
}
// end
