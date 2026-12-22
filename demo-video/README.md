# demo-video/

The film of the [site](https://tofa.stratif.io/#film) and of the README, and the
older demos, composed with [Remotion](https://www.remotion.dev).

| Composition   | Made from                                          | Gives                                                                                  |
|---------------|----------------------------------------------------|----------------------------------------------------------------------------------------|
| `Film`        | real recordings, in `src/film/takes` and `public/film` | `../landing/public/film/{tofa.mp4,tofa.webm,poster.webp}`, `../docs/readme/film*.webp` |
| `ScanCamTour` | `public/scan-cam.mov`                              | `out/demo-scan-cam.{mp4,gif}`                                                          |
| `MacAppDemo`  | `public/mac-app-raw.mov`                           | `out/demo-app.{mp4,gif}`                                                               |

```bash
npm install
npm run studio        # look at any composition, and move in it
npm run film          # the soundtrack, then out/film-master.mp4 (about a minute)
npm run film:export   # every version that is shown (needs: brew install ffmpeg webp)
```

Remotion downloads a browser the first time. To give it yours instead:
`npm run film -- --browser-executable="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"`.

## The film

Forty seconds: the life of one code, `856 429`, from its birth to the next one.
A shell, the full-screen interface and `tofa code --watch` were recorded
**during the same thirty seconds**, on the same vault: they really show the same
code at the same moment. The last command of the shell, which prints no code,
was recorded apart. The Mac app is photographed rather than recorded: its own
pages, in WebKit, at each of these seconds, with a stand-in for its Rust side.
The composition writes none of what they show.

```
scripts/film/record.py ──→ out/takes ──→ takes.mjs ──→ src/film/takes ──┐
   (real shells, real tofa)                (cells and colours)           ├─→ src/film/Film.tsx ─→ export.mjs
scripts/film/app.mjs ────→ public/film/app (the app's real pages) ───────┤
scripts/film/sound.mjs ──→ public/film/soundtrack.wav ───────────────────┘
```

- `src/film/timeline.ts`: the times, the codes and the colours. After the birth
  of the code, a second of the film is a second of the recordings.
- `src/film/Film.tsx`: the shots. `Hook.tsx` is the opening, with the phone.
- `scripts/film/sound.mjs`: the music and the sounds, computed note by note, so
  there is no licence to clear. 120 beats per minute: a second is two beats.

### Film it again

When the interface changes, on a Mac:

```bash
cargo build --release -p tofa            # from the root: it is the one that is filmed
node scripts/film/moments.mjs            # the next codes that read well
python3 scripts/film/record.py 1797972870   # films by itself when the moment comes
node scripts/film/takes.mjs
node scripts/film/app.mjs 1797972870     # any time later, with the same moment
```

Then put the two codes in `timeline.ts`. Leave the computer alone while it
films: if it is busy, the passphrase is typed before `tofa` asks for it, and
shows. The vault is the one that the site gives away
(`../landing/public/demo-vault.enc`, `winkwink`), and the clipboard is left
alone.

## The older demos

Nothing shows them any more, so they come out in `out/`, which git ignores. Their
footage lives on the maintainer's desktop and is **gitignored** (`public/*.mov`).
Drop a fresh recording at the matching path before cutting it again:
`scripts/cut-rush.mjs` holds the cuts, the speed changes and the crops, and
`src/compositions/*.tsx` the titles, the callouts and the zooms.

```bash
npm run build        # ScanCamTour: cut → mp4 → gif
npm run build:mac    # MacAppDemo: the same
```

To add one: an entry in `cut-rush.mjs`, a composition that mirrors `MacApp.tsx`
(one scene) or `Tour.tsx` (several), its line in `src/Root.tsx`, and its two
scripts in `package.json`.

## Conventions

- 30 fps; everything moves from `useCurrentFrame()`, never from CSS keyframes
  or `setInterval`.
- Deterministic: no `Math.random()`, no `new Date()`. The same input gives the
  same pictures.
- The older demos take their colours, spacing and fonts from
  `src/theme/tokens.ts`, which mirrors `../docs/design/assets/css/tokens.css`;
  the film takes them from `src/film/timeline.ts` and `src/film/fonts.ts`, which
  mirror the site.
