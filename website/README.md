# Pico's website

One page that says what Pico is, and a waitlist. It is static HTML, CSS and one small script, built with Bun. The waitlist is one serverless function, `POST /api/waitlist`. The page sets no cookies, loads no web fonts and runs no analytics. The first load is 10 files, 71 KB, or 18 KB compressed.

![The site on a desktop](screenshots/desktop.png)

## Run it

```sh
cd website && bun install
bun run dev          # http://localhost:5190, reloads as you edit; signups go to .data/waitlist.jsonl
bun run preview      # the built site, with the headers vercel.json sets
bun run test         # the waitlist endpoint and its stores (bun test)
bun run e2e          # the built site in Chromium and the iPhone's WebKit, desktop and phone sizes (Playwright)
bun run check        # types
bun run assets       # draw the images again (macOS: needs Chrome, gh and uv)
bun run export       # the waitlist as CSV
```

## Files

| Path | What it is |
|---|---|
| `index.html` | The page: hero, the panel drawn in HTML, how it works, features, Pico's poses, questions, the waitlist form |
| `src/style.css`, `src/main.ts` | Its look (the app's tokens from `ui/src/app.css`) and its script (the form, the prompt typing itself) |
| `server/waitlist.ts` | The endpoint as a Web-standard handler: checks the fields, saves, answers |
| `server/stores.ts` | Where signups go: Redis over Upstash's REST API, a webhook, or both; picked from the environment |
| `api/waitlist.ts` | The endpoint as a Vercel Function |
| `assets/` | Pico's icon and poses, drawn from `ui/src/lib/icons/art.ts`, and the breathing dot from [picolayer/assets](https://github.com/picolayer/assets) (`scripts/assets.ts`) |
| `public/` | Files served as they are: the link preview image `og.png`, `robots.txt` |
| `vercel.json` | Build settings, the content security policy, caching for `/assets/` |

## The waitlist

The form posts `email`, and optionally `name` and `role`, to `/api/waitlist`. The page's script sends JSON and shows the answer in place. Without JavaScript, the form posts normally and the page comes back at `#waitlist-joined` or `#waitlist-error`.

- **The same answer for a new email and a repeat one.** Nobody can use the form to learn who signed up. The first signup for an email is kept.
- **Spam.** A hidden field that only bots fill in (`website`): those signups get a success answer and are dropped. Posts from another site's page are refused (403). The body is capped at 4 KB.
- **Privacy.** Only what the person typed is stored, with the time and which form they used. No IP address, no user agent. Logs never contain an email address.

Where signups go comes from the environment:

| Variable | What it does |
|---|---|
| `KV_REST_API_URL`, `KV_REST_API_TOKEN` | Redis through Upstash's REST API. The Vercel Marketplace's Upstash integration sets these. `UPSTASH_REDIS_REST_URL` and `UPSTASH_REDIS_REST_TOKEN`, Upstash's own names, work too. Signups go in one hash, `waitlist`, keyed by email (`WAITLIST_KEY` changes its name). |
| `WAITLIST_WEBHOOK_URL` | Each new signup is posted here too. A Slack incoming webhook gets one line of text; any other URL gets the signup as JSON. Set alone, it is the store, and it can't tell repeat signups apart. |
| `SITE_URL` | The site's address, for the link preview image. On Vercel the production domain is used when this isn't set. |

With no store set, the endpoint answers 503 and the form says the waitlist isn't open yet. Signups are never dropped without a trace.

## To go live

Nothing is deployed, and no account, secret or domain exists yet. These steps use the recommended setup: Vercel to host, Upstash Redis from the Vercel Marketplace to store, a Slack webhook to hear about signups.

1. **Hosting.** On Vercel, import `picolayer/pico` as a new project. Set the Root Directory to `website`; `vercel.json` sets the rest (Bun, `dist/`, the function in `api/`). Every PR then gets a preview deployment.
   - Vercel's Hobby plan is free but for non-commercial, personal use only ([fair use guidelines](https://vercel.com/docs/limits/fair-use-guidelines)). A company's site needs Pro, at $20 a month per member.
   - Cloudflare Workers' free plan allows commercial use. The handler is Web-standard, so it needs a Worker entry of about ten lines that serves `dist/` and routes `/api/waitlist` to `handleWaitlist`. That entry is not written yet.
2. **The waitlist store.** In the Vercel project's Storage tab, create an Upstash Redis database from the Marketplace, on Upstash's free plan, and connect it to the project. That sets `KV_REST_API_URL` and `KV_REST_API_TOKEN`. Redeploy.
3. **Hearing about signups (optional).** Create a Slack incoming webhook for a channel such as `#waitlist`, and set `WAITLIST_WEBHOOK_URL` in the Vercel project, for Production only.
4. **The domain.** Add it in the Vercel project (Settings → Domains), and set the DNS records Vercel shows. The link preview image then uses it.
5. **A contact address.** The privacy note says "reply to any email from us", which needs an address that sends the waitlist emails and gets the replies. A privacy policy page with the company's name and that address is needed before signups from the EU or the UK.
6. **Check it.** Sign up on the live site with your own email, then run `bunx vercel env pull` and `bun run export` to see it in the list. Share the page in Slack to check the link preview.
7. **Spam, if it comes.** Add a Vercel Firewall rate limit on `/api/waitlist`, such as 10 requests a minute per IP, or turn on BotID.

## Notes

- The Vercel preview toolbar is blocked by the content security policy on preview deployments. The site works without it.
- `scripts/assets.ts` writes the images that are committed. Run it again when Pico's icon or poses change in `ui/src/lib/icons/art.ts`.
