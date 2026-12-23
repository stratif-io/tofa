# Deploying `tofa.stratif.io`

The landing site ships as a **Docker image** on GHCR. The image bundles the
Astro build with a tiny nginx that serves static files. The OVH server runs
the container on the shared `stratifio-net` Docker network; the host Caddy
(provisioned by `papa-data-infra`) reverse-proxies `tofa.stratif.io` to it.

## Flow

Merging a change to `landing/**` into `main` puts it online.
[`landing-deploy.yml`](../.github/workflows/landing-deploy.yml):

1. Runs the checks of [`landing.yml`](../.github/workflows/landing.yml) again:
   types, unit tests, browser tests on the image itself, Lighthouse.
2. Builds the image and pushes it to GHCR, as
   `ghcr.io/stratif-io/tofa-landing:<full sha of the commit>` and `:latest`.
3. Starts that image on GitHub's machine: a broken image stops here, and the site
   stays as it was.
4. Asks the server to put this version online. It starts next to the one that is
   online, and replaces it only when it works: visitors notice nothing.
5. Fetches `https://tofa.stratif.io/`, as a visitor does.
6. Gives the addresses of the pages to [IndexNow](https://www.indexnow.org), which
   Bing and others read. Its key is a file in `public/`, and not a secret: it only
   proves that we own the site. If this step fails, the site is online all the same.

How the container runs on the server (Compose file, network, Caddy) is described
in `papa-data-infra`: `server/apps/tofa.yaml`, and "Applications" in its README.

The server's SSH key is written in the workflow (`SERVER_KEY`). Change it there
if the server is ever reinstalled: `ssh-keyscan -t ed25519 <server>`.

## Secrets required (GitHub Actions on this repo)

The jobs of `landing-deploy.yml` that use a secret declare `environment: OVH-PROD`, so the
following secrets live on the **OVH-PROD** environment (mirrors the
`stratif.io-saas` layout — repo-level for nothing, env-scoped for everything):

| Secret | Purpose |
|---|---|
| `DEPLOY_KEY` | SSH key that can put a version of this site online on `ns3150446.ip-51-83-100.eu`, and nothing else. `papa-data-infra`'s `scripts/deploy-key.sh` makes a new one. |
| `TOFA_UMAMI_WEBSITE_ID` | Umami site id (UUID) for `tofa.stratif.io`; baked into the image at build time as `PUBLIC_UMAMI_WEBSITE_ID`. (Named `TOFA_…` to avoid colliding with the `UMAMI_WEBSITE_ID` secret already in use on other repos.) Leave unset to ship without analytics. |

Create the `OVH-PROD` environment once at
https://github.com/stratif-io/tofa/settings/environments — no required
reviewers or deployment branch rules needed; the environment exists solely
to scope these secrets. `TOFA_UMAMI_WEBSITE_ID` is synced from Bitwarden by
`papa-data-infra`'s `scripts/sync-secrets.sh`.

The built-in `GITHUB_TOKEN` handles GHCR auth in two places:
- **Build/push** (workflow runner): `docker/login-action` uses it to push to GHCR.
- **Pull on OVH host**: the workflow sends it along with the version. The server
  forgets it at the end of the deployment, and the package can stay **private**.

## Umami analytics

Visits and click events are reported to the self-hosted Umami at
`analytics.stratif.io` (which already runs on the same OVH box and is wired
into Caddy with public bypasses on `/script.js` and `/api/send`).

**Setup (one-time):**

1. Open `https://analytics.stratif.io`, log in, and add a website for
   `tofa.stratif.io`. Copy the generated **Website ID** (a UUID).
2. Set it as a GitHub Actions secret on this repo: `TOFA_UMAMI_WEBSITE_ID`.
   (The `TOFA_` prefix avoids collision with the `UMAMI_WEBSITE_ID` secret
   already in use on other repos that track different sites.)
3. The next deploy bakes it into the image as `PUBLIC_UMAMI_WEBSITE_ID`
   (Astro env). The build emits the `<script>` tag only when the var is
   present, so local dev / unconfigured environments ship without tracking.

**Tracked events** (via `data-umami-event` attributes; visible under
*Events* in the Umami dashboard):

| Event | Where |
|---|---|
| `link-topbar-{film,import,security,guides,docs,github}` | top bar |
| `cta-hero-install`, `cta-hero-film`, `cta-hero-copy` | first screen: its two buttons, and a click on the code |
| `cta-bar-install` | the bar that follows the visitor, and the one of the other pages |
| `link-bar-guides` | the bar of the other pages |
| `film-play` | "Play with sound" |
| `link-film-page` | "step by step", under the film of the first page |
| `film-moment-{0,4,9,15,17,21,23,27}` | a shot of the film, on its page: the second where it starts |
| `demo-shell` | a command was run in the shell |
| `demo-tui-{view,find,hide,copy}` | a key was used in the full-screen terminal |
| `demo-app-{open,copy}` | the Mac app |
| `demo-vault-{unlock,download}` | the vault |
| `demo-qr-tap` | the QR code, on a phone |
| `install-tab-{shell,macos,cargo,source}` · `install-copy-{shell,macos,cargo,source,quarantine}` · `install-download-dmg` · `install-dmg-notarized-info` | Install section |
| `faq-open-{1..11}` | FAQ |
| `cta-install-star`, `link-footer-{docs,guides,releases,github,discussions,contribute,license,stratif}` | end of the page |
| `link-guide-{aws,google,authy,mac-apps,totp-cli,export}` | links to a guide, on the first page |
| `guide-install-copy`, `film-install-copy` | the command to install, at the end of a guide and of the page of the film |
| `link-scripts-docs`, `link-import-issue`, `link-security-{threat-model,deny}`, `link-compare-pr`, `link-install-unsigned-build` | links in the text |
| `easter-egg-wink` | Sir Wink, at the bottom |

## Running the image locally

```bash
cd landing
make docker-run          # → http://localhost:8080
make docker-stop
```

## Reverting

Revert the commit in a pull request: merging it deploys the previous site.

To go back at once, run the "Put it online" job of an earlier deployment again
(GitHub allows it for 30 days). From your computer, any commit will do, if your
own SSH key opens the server:

```bash
echo "GITHUB_TOKEN=$(gh auth token)" | # with the right to read packages
  ssh ubuntu@ns3150446.ip-51-83-100.eu \
  'SSH_ORIGINAL_COMMAND=<full sha of the commit> bash infra/apps/deploy.sh tofa'
```

## Image internals

- Astro builds the pages with the Node.js of [`.nvmrc`](./.nvmrc), and nginx
  serves `dist/`.
- [`nginx.conf`](./nginx.conf): hashed files are kept for a year, pictures for a
  month, and pages are asked for again each time. The security policy lists every
  origin that the pages may use: **add the new one there** when a page needs it.
- The outer Caddy handles TLS, HSTS, `X-Content-Type-Options` and
  `Referrer-Policy`.

## Verifying a deploy

After the workflow completes:

```bash
curl -sI https://tofa.stratif.io/ | head
curl -sI https://tofa.stratif.io/og.png | head
curl -sI https://tofa.stratif.io/film/tofa.mp4 | head
curl -s  https://tofa.stratif.io/sitemap-index.xml | head -5
curl -s  https://tofa.stratif.io/robots.txt
```
