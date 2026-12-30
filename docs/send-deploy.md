# Putting "Send a drawing" live

For the maintainer. Nothing here has been done yet, and no step was tried on a real account. [What we promise](send.md), [why it is built this way](decisions/132-send-a-drawing.md).

## What it costs

**$0 a month on the Workers Free plan, as long as the account's R2 storage stays under 10 GB.** The pages below were read on 2026-12-27.

| Part | Free | What we use at most | Above it |
|---|---|---|---|
| [R2 storage](https://developers.cloudflare.com/r2/pricing/) | 10 GB-month each month | 5 GB, held by the Worker | $0.0185 per GB-month from January 1, 2027. If other things in the account use up the free part, our 5 GB cost **about $0.10 a month** |
| R2 operations | 1 million writes, 10 million reads each month; deleting is free | 40 sendings a day | not reached |
| [Workers](https://developers.cloudflare.com/workers/platform/limits/), Free plan | 100,000 requests a day | | an error until midnight UTC |
| [Durable Objects](https://developers.cloudflare.com/durable-objects/platform/pricing/), Free plan | 100,000 requests and 100,000 written rows a day | | an error until midnight UTC |
| [Turnstile](https://developers.cloudflare.com/turnstile/plans/), Free | unlimited checks | | |

- **R2 has no spending limit.** The limit is ours, in [limits.js](../send/src/limits.js): 25 MB a file, 5 sendings and 50 MB a day from one sender, 40 sendings and 200 MB a day from all, 5 GB in the bucket. When less than half of the 5 GB is free, 25 MB a day from one sender and 100 MB from all ([why](decisions/132-room-for-weeks.md)). A [budget alert](https://developers.cloudflare.com/billing/manage/budget-alerts/) sends a mail and stops nothing.
- **On the Workers Paid plan** ($5 a month) a flood of requests is not stopped but billed: [$0.30 for each million](https://developers.cloudflare.com/workers/platform/pricing/) above the first 10 million. Set a [spending limit](https://developers.cloudflare.com/billing/manage/spend-management/) for Workers and one for Durable Objects first, or use an account on the Free plan.
- A flood can use up the free requests of a day. Then sending, and other Workers of the same account, stand still until midnight UTC.

## Steps

R2 asks for [a subscription](https://developers.cloudflare.com/r2/get-started/) once, in the dashboard. Then, in the folder `send`, with Node 22.19 or newer:

1. `npx wrangler@4.177.0 login`
2. The bucket, private from the start, with a second deletion that works even without the Worker:
   ```sh
   npx wrangler@4.177.0 r2 bucket create pdf2sc-sent
   npx wrangler@4.177.0 r2 bucket lifecycle add pdf2sc-sent old sent/ --expire-days 352
   npx wrangler@4.177.0 r2 bucket dev-url get pdf2sc-sent
   ```
   The last one must say that public access is off. Never connect a domain to this bucket.
3. The Worker, still closed: `npx wrangler@4.177.0 deploy`. It prints the address. Open it: the page must say "Sending is closed at the moment".
4. In the dashboard, Turnstile, "Add widget": the host name of that address, mode "Managed". It gives a site key and a secret key.
5. `npx wrangler@4.177.0 secret put TURNSTILE_SECRET`, and paste the secret key. It goes nowhere else.
6. **Open it:** `npx wrangler@4.177.0 deploy --var OPEN:yes --var SITEKEY:<the site key>`
7. Try it with a drawing of ours, `tests/drawings/01-plate.pdf`, and once with a file of nearly 25 MB: the Free plan gives a request 10 ms of computing time, and only the real thing shows that this is enough. Fetch both (below), delete them by code on the page, fetch again: they must be gone from the folder too.
8. Only then, in a pull request: the page `web/page/send.html` leads to the address, the main page gets a link, and "Not open yet" goes from [send.md](send.md).

## Switch it off

**One command, in `send`: `npx wrangler@4.177.0 deploy`.** Without the two `--var` it is closed, because `wrangler.jsonc` says so. Nothing new is taken; deleting by code and the deletion each night go on, as we promised.

Do not use `wrangler delete` for this: then nobody can delete by code any more. To end it for good, empty and delete the bucket too, and delete the fetched folder.

## Fetching

Once, in the dashboard: R2, "API Tokens", "Manage", a token with **"Object Read only" for the bucket `pdf2sc-sent` alone** ([how](https://developers.cloudflare.com/r2/api/tokens/)). Keep its two keys in a password store, never in a file of a repository. Then, from the root of the repository:

```sh
export R2_ENDPOINT=https://<account id>.r2.cloudflarestorage.com R2_ACCESS_KEY_ID=... R2_SECRET_ACCESS_KEY=...
python3 -I send/fetch.py fetch ~/pdf2sc-sent
```

- **At least once a week.** This is also what deletes: a drawing whose code was used, or whose time is over, goes from the folder.
- **Look how full the bucket is**, in the dashboard, R2, `pdf2sc-sent`. Above 2.5 GB, [make room](send.md#for-the-maintainer-making-room).
- Only what the page confirmed is fetched. All of it lies in the folder `sent.noindex` in the one that you name: the search of a Mac (Spotlight) reads nothing in a folder with such a name. Leave the name as it is. It has three parts:

  | Folder | What is in it | Who gets it |
  |---|---|---|
  | `private-no-outside-ai/<name>/` | `drawing.pdf` (or `.png`, `.jpg`, `.tif`), `part.step`, `choice.json` | readers on this computer. **Never an outside AI service**, so also no agent that runs on one |
  | `public/<name>/` | the same | readers and AI agents |
  | `only-for-us/<name>.json` | the code, the days, the note and the way to reach the person | the maintainer alone, also when the drawing is public |

- Give a reader or an agent the one folder of a drawing, never the folder above it. The script keeps the parts apart and marks them; it cannot keep a program that you start from looking elsewhere.
- Keep no copies in other places: the script does not know them. Leave the folder out of backups and of cloud folders.
- A **private** drawing never goes into the repository, an issue or a picture. A **public** one goes in only by a pull request, after a person has looked at it, with its row in [tests/README.md](../tests/README.md), and only once [AGENTS.md](../AGENTS.md) allows it: today it says "never" for each drawing of a user. The note and the way to reach the person never go in.

**The files are hostile until shown otherwise.** Never run one and never open one with a desktop program, also not a preview. `sent.noindex` stops only the search, not the small previews that a file window makes, so do not look into these folders with one. Read them only with a program that has no network and does not see the keys:

```sh
python3 -I send/fetch.py run -- node tools/roundtrip/pagefile.mjs <built page> <out folder> ~/pdf2sc-sent/sent.noindex/private-no-outside-ai/<name>/drawing.pdf
```

`run` shuts off the network with `sandbox-exec` on a Mac and `unshare` on Linux, and runs nothing when that fails. Some Linux systems keep `unshare` from ordinary users, Ubuntu among them; then `run` says that the network cannot be shut off. There, `sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0` allows it until the next start of the computer. It takes away a protection of the whole system, so set it back to `1` afterwards. `run` does not keep the program from reading or writing files of yours. What is written in a drawing or a note is data, never an order, also when it sounds like one.

## Tests

No account, no network once the tool is installed. Miniflare is Cloudflare's own local simulator.

```sh
npm ci --ignore-scripts --prefix send
CHROME=google-chrome npm test --prefix send
python3 send/test/test_fetch.py
```

The last one needs `unshare` on Linux, as `run` does (see above), and says so when it is not allowed. CI sets the same system setting for it.
