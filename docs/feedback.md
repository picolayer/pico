# Feedback on cards

In developer mode, an open card has **Feedback** (Mac: under the open card; iPhone: More →
Feedback…). What you say is kept with the card as it was (its JSON, `snapshot`), and the card stays
up. Nothing is told to the lead yet; putting a card away with a reason still is.

## Going over it

With an agent (Claude Code in this repo), read what's open:

```sh
curl -s -H "Authorization: Bearer $(cat ~/Library/Application\ Support/pico/token)" \
  http://127.0.0.1:7517/v1/feedback | jq '[.[] | select(.addressed_at == null)]'
```

Each comment has `about` (`c5`, `d12`), `title`, `said`, and `snapshot`: enough to see what the card
looked like and why it was off. Fix what it points at, then mark it dealt with, saying how:

```sh
curl -s -X PUT -H "Authorization: Bearer $(cat ~/Library/Application\ Support/pico/token)" \
  -H 'Content-Type: application/json' -d '{"addressed":"cards name the crate now (abc1234)"}' \
  http://127.0.0.1:7517/v1/feedback/3
```

`{}` opens it again. Settings → Developer (Mac) and Settings → Feedback on Cards (iPhone) list it
all, with Dealt With / Open Again.

## Later

- The lead learns from it by itself, as it does from what you say when putting a card away.
- Feedback outside developer mode.
