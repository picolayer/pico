// `POST /api/waitlist` as a Vercel Function (Node.js, the default runtime). Everything it does is in
// `server/waitlist.ts`; where signups go comes from the environment (`server/stores.ts`).
import { storeFromEnv } from '../server/stores.js'
import { handleWaitlist } from '../server/waitlist.js'

export async function POST(request: Request): Promise<Response> {
  return handleWaitlist(request, storeFromEnv(process.env))
}
