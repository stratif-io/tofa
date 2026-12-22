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
3. Starts that image on GitHub's machine with [`compose.yaml`](./compose.yaml),
   the file that the server runs: a broken image stops here, and the site stays
   as it was.
4. Replaces the container on the server. Visitors who arrive at that moment wait
   a second or two: Caddy holds their request.
5. Fetches `https://tofa.stratif.io/`, as a visitor does.

Caddy (managed by `papa-data-infra`) already routes `tofa.stratif.io` to the
name `tofa-landing`, which `compose.yaml` gives to the container.

The server's SSH key is written in the workflow (`SERVER_KEY`). Change it there
if the server is ever reinstalled: `ssh-keyscan -t ed25519 <server>`.

## Secrets required (GitHub Actions on this repo)

The jobs of `landing-deploy.yml` that use a secret declare `environment: OVH-PROD`, so the
following secrets live on the **OVH-PROD** environment (mirrors the
`stratif.io-saas` layout — repo-level for nothing, env-scoped for everything):

| Secret | Purpose |
|---|---|
| `OVH_SSH_PRIVATE_KEY` | SSH key for `ubuntu@ns3150446.ip-51-83-100.eu` |
| `TOFA_UMAMI_WEBSITE_ID` | Umami site id (UUID) for `tofa.stratif.io`; baked into the image at build time as `PUBLIC_UMAMI_WEBSITE_ID`. (Named `TOFA_…` to avoid colliding with the `UMAMI_WEBSITE_ID` secret already in use on other repos.) Leave unset to ship without analytics. |

Create the `OVH-PROD` environment once at
https://github.com/stratif-io/tofa/settings/environments — no required
reviewers or deployment branch rules needed; the environment exists solely
to scope these secrets. Then sync from Bitwarden via `papa-data-infra`'s
`scripts/sync-secrets.sh`.

The built-in `GITHUB_TOKEN` handles GHCR auth in two places:
- **Build/push** (workflow runner): `docker/login-action` uses it to push to GHCR.
- **Pull on OVH host**: Docker runs on GitHub's machine and drives the server
  over SSH (`DOCKER_HOST`), so the token never reaches the server's disk, and the
  package can stay **private**.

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
| `cta-hero-install`, `cta-hero-demos` | Hero CTAs |
| `link-topbar-github`, `link-footer-{docs,install,releases,github,discussions,contribute,license}` | nav + footer |
| `install-tab-{macos,linux,cargo,source}` · `install-copy-{macos,linux,cargo,source}` | Install section |
| `demo-{tour,scan-cam,app}` | Demo gallery clicks |
| `faq-open-{1..9}` | FAQ accordion items |
| `link-security-threat-model`, `link-import-docs`, `link-import-issue`, `link-install-unsigned-build` | inline prose links |

## Running the image locally

```bash
cd landing
make docker-run          # → http://localhost:8080
make docker-stop
```

## Reverting

Revert the commit in a pull request: merging it deploys the previous site.

To go back at once, run the "Put it online" job of an earlier deployment again
(GitHub allows it for 30 days). From your computer, any commit will do:

```bash
docker login ghcr.io -u <your-gh-user> # a token with read:packages: the package is private
export VERSION=<full sha of the commit>
export DOCKER_HOST=ssh://ubuntu@ns3150446.ip-51-83-100.eu
docker compose -f landing/compose.yaml up --detach --wait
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
curl -s  https://tofa.stratif.io/sitemap-index.xml | head -5
curl -s  https://tofa.stratif.io/robots.txt
```
