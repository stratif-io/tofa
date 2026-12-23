# tofa.stratif.io — landing page

Astro + React islands + Tailwind, built into a static site. Ships as a Docker
image to GHCR; the OVH server runs it on `stratifio-net` behind the shared Caddy
reverse-proxy. See [DEPLOY.md](./DEPLOY.md) for full operational details.

## Quick reference

```bash
make install        # npm ci
npm run dev         # work on it, at :4321
make build          # → dist/
make preview        # serve dist/ locally at :4321
make test           # vitest: the codes, the clock, the shell, the vault
make e2e            # playwright, on what `make build` made (or on `docker run -p 4321:80`)
make lhci           # build + Lighthouse CI gates
make icons          # draw the icons again, from public/favicon.svg
make og             # draw the Open Graph image again
make readme         # draw the header of the project's README again
make docker-build   # build the production image (tag tofa-landing:dev)
make docker-run     # build + run locally on :8080
make docker-stop    # stop + remove the local container
```

Deploys to production happen automatically when `main` is pushed with changes
under `landing/**`. See `.github/workflows/landing-deploy.yml`.

## The page is a countdown

The first screen shows the real code of the demo account, and a flat field of
colour that empties as the code dies: violet, amber under ten seconds, red under
five, as in TOFA itself. The rest of the page follows from it, so a change
should keep to these rules:

- **One clock.** Everything that shows a code reads `src/lib/clock.ts`: the
  first screen, the shell, the full-screen terminal and the Mac app turn over
  together, with the visitor's own `tofa`.
- **`--now` is the colour of the moment.** `src/lib/gauge.ts` keeps `data-urgency`
  on `<html>`, and `globals.css` does the rest. Nothing else changes colour.
- **Flat.** No gradient, no shadow, no card, no line. Sections are told apart by
  the colour of their ground.
- **What is shown is true.** The shell answers what `tofa` answers, the vault is
  a real one that the page really decrypts, and the film shows the real
  interfaces. When the product changes, so do they. The comparison and the guides
  only say what the page of each app says.
- **Nothing waits for a script to be read.** Without JavaScript, the page shows
  one moment of the countdown. With reduced motion, the codes still change, but
  nothing moves. Both keep all the text.

## Where stuff lives

- `src/pages/index.astro` — the sections, in order. `src/pages/film.astro` — the film,
  and its shots in words. `src/pages/guides/` — the guides.
- `src/components/*.astro` — each section; `*.tsx` — its parts that work: the
  shell, the full-screen terminal, the Mac app, the vault, the install tabs.
- `src/lib/` — what they share: codes (`totp.ts`), clock (`clock.ts`), block
  digits (`blocks.ts`), demo accounts (`demo.ts`), what the shell answers
  (`shell.ts`), the vault (`vault.ts`, and `open.ts` that decrypts it), the words of
  the film (`film.ts`), what search engines read (`seo.ts`, `schema.ts`).
- `src/styles/globals.css` — colours, type sizes, the countdown.
- `src/content/faq.json` — FAQ entries (drives both UI and JSON-LD schema). Their
  `code` and [links](/guides) are written as in Markdown.
- `src/content/guides/*.md` — one guide each, at `/guides/<name of the file>`.
- `public/film/`, `public/guides/` — the film, and the picture of each guide, made by
  [`../demo-video`](../demo-video).
- `public/demo-vault.enc` — a real vault, with the accounts of `src/lib/demo.ts`.
  Its passphrase is `winkwink`: the page gives both away.
- `Dockerfile` + `nginx.conf` — production image.
- `.github/workflows/landing.yml` — the checks; `landing-deploy.yml` — build, push, deploy.

## Guides

People do not look for TOFA: they look for “Google Authenticator on Mac”, or for
a way out of Authy. Each guide answers one such question, and is worth reading
even by somebody who ends up with another app. To add one, write
`src/content/guides/<address>.md`. `src/content.config.ts` says what goes at its
top, and the build refuses a title or a description that search engines would cut.

- **The answer comes first**, whole, in `answer`.
- **Run every command, and read every page that you quote**, then write that day
  in `checked`: the page shows it, and so does the site map.
- **Draw its answer**: a picture that says it at a glance, with a component in
  `../demo-video/src/film/GuidePictures.tsx`. The page shows it, and so do a shared link
  and the results of a search. Then describe it in `picture`.
- **Say when something else is better.** A guide that only sells is of no use, and
  search engines think so too.
- **No comment inside a command**: zsh, the shell of the Mac, does not accept one
  where people paste.

A deployment tells Bing and others which pages to read again. Google finds them
through the site map.

## Search engines

What Google says that it reads, in December 2026, and what follows from it here:

- **An icon is not an SVG**: `favicon.png` is for Google, `favicon.svg` for browsers.
- **A video is found on a page of its own**, where it is the subject. So the film is
  described on `/film` only, with the second where each shot starts.
- **The picture of a result is not a logo, nor a slogan**: each guide has its own, and
  the first page gives `tofa-terminal-and-menu-bar.webp`. `og.png`, with its headline,
  is for the links that people share.
- **What the structured data says is on the page too**: the date, who wrote it, the
  picture. The browser tests compare them.

## Fonts

`src/assets/fonts/` holds only the characters that the site uses, 46 KB in all.
**A new character on the page may be missing**: add it to
[`scripts/fonts.py`](./scripts/fonts.py), which says how to cut the fonts again.
The text is in Schibsted Grotesk. JetBrains Mono is for code and terminals;
Inter and Fraunces only draw the window of the Mac app, which uses them.
