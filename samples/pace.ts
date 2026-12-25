import { Acyka } from '@acyka/api';
declare const clientId: string, clientSecret: string;
declare function gauge(left: number | undefined): void;
// show
const acyka = new Acyka({
  clientId, clientSecret,
  retries: 3, // 0 turns it off
  maxWait: 65_000, // a longer wait is a RateLimited instead
  onPace: ({ remaining }) => gauge(remaining)
});
// end
void acyka;
