# demo-video/

The [film](https://tofa.stratif.io/film) of the site and of the README, the pictures
of the [guides](https://tofa.stratif.io/guides), and the older demos, composed with
[Remotion](https://www.remotion.dev).

| Composition     | Made from                                              | Gives                                                                                   |
|-----------------|--------------------------------------------------------|-----------------------------------------------------------------------------------------|
| `Film`          | real recordings, in `src/film/takes` and `public/film` | `../landing/public/film/{tofa.mp4,tofa.webm,poster.webp}`, `../docs/readme/film*.webp`  |
| `ThreeFaces`    | the same recordings                                    | `../docs/book/src/three-faces.webp`, `../landing/public/tofa-terminal-and-menu-bar.webp` |
| `GuidePictures` | the same, and the accounts of the demo vault           | `../landing/public/guides/*.png`, one for each guide                                    |
| `ScanCamTour`   | `public/scan-cam.mov`                                  | `out/demo-scan-cam.{mp4,gif}`                                                           |
| `MacAppDemo`    | `public/mac-app-raw.mov`                               | `out/demo-app.{mp4,gif}`                                                                |

```bash
npm install
npm run studio        # look at any composition, and move in it
npm run film          # the soundtrack, then out/film-master.mp4 (about a minute)
npm run film:faces    # the picture of the documentation
npm run film:guides   # the pictures of the guides, straight to the site (needs: brew install ffmpeg)
npm run film:export   # every version that is shown (needs: brew install ffmpeg webp)
```

Remotion downloads a browser the first time. To give it yours instead:
`npm run film -- --browser-executable="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"`.

## The film

Half a minute: what a person does with TOFA. A site shows a QR code, `tofa scan`
reads it, the account stays in the vault of the computer, and the code is there
when a site asks for it. One idea for each shot, and few words: when something
has to be added, take something else out.

What the film shows of TOFA is real, and the composition writes none of it:

- **The scan** was recorded on an empty vault. The screen that it reads is a
  picture of the film itself.
- **The shell and the full-screen terminal** were recorded during the same
  thirty seconds, on the same vault, so they show the same code: `856 429`.
- **The Mac app** is photographed rather than recorded: its own pages, in
  WebKit, at each of these seconds, with a stand-in for its Rust side.

```
scripts/film/record.py ──→ out/takes ──→ takes.mjs ──→ src/film/takes ──┐
   (real shells, real tofa)                (cells and colours)           ├─→ src/film/Film.tsx ─→ export.mjs
scripts/film/app.mjs ────→ public/film/app (the app's real pages) ───────┤
scripts/film/sound.mjs ──→ public/film/soundtrack.wav ───────────────────┘
   (public/film/music.opus, and its sounds)
```

- `src/film/script.ts`: when everything happens. The picture and the sound both
  read it: move a scene there, and its sound follows.
- `src/film/Film.tsx`: the shots. `Pages.tsx` is the site that asks,
  `Laptop.tsx` the computer that keeps, `MenuBar.tsx` the app.
- `scripts/film/sound.mjs`: the music, cut where the picture is cut, and the
  sounds, which it computes. 120 beats per minute: a second is two beats.
- `src/film/ThreeFaces.tsx` is not in the film: it is the picture that opens the
  documentation.

### The music

[Retro Synths](https://freemusicarchive.org/music/holiznacc0/power-pop/retro-synths/),
by HoliznaCC0, who gave it to the public domain
([CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/)). `music.opus`,
in `public/film`, is its first hundred seconds.

It comes out of a small loudspeaker while the site talks about a phone, fills the
room once it is about a computer, and goes on behind the lid when the lid shuts.

To change it, take a track that is in the public domain too, and at 120 beats per
minute. In `sound.mjs`, `CUTS` says which part of it plays when, `ROOT` is the
note of its key, and `MUSIC` is how loud it is.

### Film it again

When the interface changes, on a Mac:

```bash
cargo build --release -p tofa               # from the root: it is the one that is filmed
node scripts/film/moments.mjs               # the next codes that read well
npm run film:screen                         # the screen that the scan reads
python3 scripts/film/record.py 1797972870   # films by itself when the moment comes
node scripts/film/takes.mjs
node scripts/film/app.mjs 1797972870        # any time later, with the same moment
```

Then put the new code in `src/film/timeline.ts`. Leave the computer alone while
it films: if it is busy, the passphrase is typed before `tofa` asks for it, and
shows. The vault is the one that the site gives away
(`../landing/public/demo-vault.enc`, `winkwink`). Your screen and your clipboard
are left alone.

After a change of length, or of a shot, say it to `../landing/src/lib/schema.ts`, to
`../landing/src/lib/film.ts`, which tells the shots in words, and to the captions,
`../landing/public/film/tofa.en.vtt`: a test of the site checks all three.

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
