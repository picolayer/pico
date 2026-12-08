# Pico's website

One page that says what Pico is, and a waitlist. It is static HTML, CSS and one small script, built with Bun and published to GitHub Pages. The waitlist is a Google Apps Script web app that saves each signup as a row in a Google Sheet. The page sets no cookies, loads no web fonts and runs no analytics. The first load is about 100 KB, or 45 KB compressed.

![The site on a desktop](screenshots/desktop.png)

## Run it

```sh
cd website && bun install
bun run dev          # http://localhost:5190, reloads as you edit; signups go to .data/waitlist.json
bun run preview      # the built site, as GitHub Pages serves it
bun run test         # the waitlist's Apps Script and the page build (bun test)
bun run e2e          # the built site in Chromium and the iPhone's WebKit, desktop and phone sizes (Playwright)
bun run check        # types, and that apps-script/Code.gs matches its source
bun run apps-script  # write apps-script/Code.gs again after changing the waitlist
bun run assets       # draw the images again (macOS: needs Chrome, gh and uv)
```

Locally, the waitlist is the real `Code.gs` running on a stand-in for Google (`scripts/google.ts`), with the Sheet kept in a JSON file. The end-to-end tests serve it on another port, so the form posts to another origin, as the live form posts to Google.

## Files

| Path | What it is |
|---|---|
| `index.html` | The page: hero, the panel drawn in HTML, how it works, features, Pico's poses, questions, the waitlist form |
| `src/style.css`, `src/main.ts` | Its look (the app's tokens from `ui/src/app.css`) and its script (the form, the prompt typing itself) |
| `src/signup.ts` | What a signup is and how its fields are checked, shared by the page and the Apps Script |
| `apps-script/waitlist.ts` | The waitlist's backend: checks the fields, adds the row, answers |
| `apps-script/Code.gs` | The same, bundled into the one file pasted into Google's editor (`bun run apps-script`; CI fails when it's stale) |
| `scripts/build.ts` | The build: bundles the page into `dist/`, points the form at `WAITLIST_URL`, adds the content security policy |
| `scripts/google.ts` | The stand-in for Google that dev, the tests and the end-to-end tests run `Code.gs` on |
| `assets/` | Pico's icon and poses, drawn from `ui/src/lib/icons/art.ts`, and the breathing dot from [picolayer/assets](https://github.com/picolayer/assets) (`scripts/assets.ts`) |
| `public/` | Files served as they are: the link preview image `og.png`, `robots.txt` |
| `../.github/workflows/website.yml` | Publishes `dist/` to GitHub Pages on a push to main that changes `website/`, once `WAITLIST_URL` is set |

## The waitlist

GitHub Pages only serves files, so the form posts to a Google Apps Script web app, which adds a row to a Google Sheet: when, email, name, role, and which form. The page's script sends the fields as a plain form body (`reply=json`), which Google takes from another site without a preflight, and shows the answer in place. Google answers every request with 200, so the body says how it went: `{ ok: true }` or `{ ok: false, error, message }`. Without JavaScript, the form posts normally and the visitor lands on a short page from Google that says how it went.

- **The same answer for a new email and a repeat one.** Nobody can use the form to learn who signed up. The first signup for an email is kept.
- **Checked twice, by one set of rules.** The page checks the fields before sending and the script checks them again before saving, both with `src/signup.ts`.
- **Spam.** A hidden field that only bots fill in (`website`): those signups get a success answer and are dropped. The body is capped at 4 KB. Google doesn't tell the script who is posting (no IP address, no Origin), so there is no rate limit.
- **The Sheet stays a list.** A cell that starts with `=`, `+`, `-` or `@` is saved as text, never as a formula.
- **Privacy.** Only what the person typed is stored, with the time and which form they used. The script asks Google for access to its own Sheet only (`@OnlyCurrentDoc`). Its error log never contains an email address.

## To go live

Nothing is published, and no Sheet, script, variable or domain exists yet. Five steps, in order:

1. **Turn on GitHub Pages.** `picolayer/pico` is private and the picolayer organization is on GitHub Free, which publishes Pages from public repositories only. Pick one:
   - Upgrade picolayer to GitHub Team, $4 a member a month ($8 for its 2 members today), in [the organization's billing settings](https://github.com/organizations/picolayer/settings/billing). The site stays in this repository; the site itself is public either way.
   - Or move `website/` into a new public repository, with `.github/workflows/website.yml` (its paths lose the `website/` prefix). The site builds on its own; only `bun run assets` reads Pico's icon art from `ui/`.

   Then, in [the repository's Pages settings](https://github.com/picolayer/pico/settings/pages), set Source to **GitHub Actions**.
2. **The Sheet and its script.** With the Google account that should own the list:
   1. Create a Google Sheet, such as "Pico waitlist".
   2. In the Sheet, open Extensions, then Apps Script. Replace everything in `Code.gs` with [`apps-script/Code.gs`](apps-script/Code.gs), and save.
   3. Deploy, then New deployment. Type: Web app. Execute as: **Me**. Who has access: **Anyone**. Deploy, and allow the access Google asks for (this Sheet only).
   4. Copy the web app URL, which ends in `/exec`. Opening it should say "Pico's waitlist is running."

   A Google Workspace admin can turn off **Anyone** for web apps. If it isn't offered, the admin has to allow it, or use another account.
3. **Point the site at it.** In [the repository's Actions variables](https://github.com/picolayer/pico/settings/variables/actions), add `WAITLIST_URL` with the `/exec` URL. Then run the Website workflow from [Actions](https://github.com/picolayer/pico/actions/workflows/website.yml) (Run workflow), or push a change under `website/`. The site is then at https://picolayer.github.io/pico/.
4. **The domain.** In the Pages settings, set the custom domain, add the DNS records GitHub shows, and turn on Enforce HTTPS. Run the workflow again, so the link preview image uses the domain.
5. **A contact address.** The privacy note says "reply to any email from us", which needs an address that sends the waitlist emails and gets the replies. A privacy policy page with the company's name, that address and where signups are kept (Google) is needed before signups from the EU or the UK.

Then check it: sign up on the live site with your own email, and look for the row in the Sheet's Waitlist tab. Share the page in Slack to check the link preview. To hear about each signup, turn on the Sheet's notifications (Tools, then Notification settings).

**Changing the waitlist later.** After a change to `apps-script/waitlist.ts` or `src/signup.ts`, run `bun run apps-script` and commit `Code.gs` (CI fails until you do). Paste the new `Code.gs` into the editor, then Deploy, Manage deployments, edit, Version: New version, Deploy. The `/exec` URL stays the same.

## Notes

- **Not yet tried against Google itself.** The stand-in answers as Google documents: a POST runs `doPost`, and JSON comes back through a redirect to `script.googleusercontent.com`, readable from any site. The first signup on the live site is the real check. If the row appears but the form says "Your signup did not go through", the browser could not read Google's answer.
- **To try the web app from a terminal,** use `curl -L -d 'email=you@example.com&reply=json' <the /exec URL>`. With `-X POST`, curl repeats the POST on Google's redirect, and Google answers 404.
- **Without JavaScript,** the visitor ends up on Google's page, under Google's note that a user made the app. They come back with the Back button.
- **GitHub Pages can't send headers.** The content security policy is a `<meta>` in the page, so it can't carry `frame-ancestors` (another site can frame the page), and there is no `nosniff` header.
- **The address on Pages** is https://picolayer.github.io/pico/ until there is a domain. Every path in the page is relative, so it works under `/pico/`.
- `scripts/assets.ts` writes the images that are committed. Run it again when Pico's icon or poses change in `ui/src/lib/icons/art.ts`.
