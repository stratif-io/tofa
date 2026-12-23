import React from "react";
import { AbsoluteFill, Audio, interpolate, staticFile, useCurrentFrame } from "remotion";
import { Caption, heavy } from "./Caption";
import { Laptop, LID_TOP } from "./Laptop";
import { App, MenuBar, Pointer, TRAY_FROM_RIGHT } from "./MenuBar";
import { CARD, light, QR, SetUp, SignIn } from "./Pages";
import { Card, cardSize } from "./Qr";
import { END, LENGTH, SCAN, SCREEN, SHELL, SIGNED, TRAY, VAULT } from "./script";
import { SirWink } from "./SirWink";
import scan from "./takes/scan.json";
import shell from "./takes/shell.json";
import tui from "./takes/tui.json";
import { Terminal, TerminalWindow, WIDTH_OF_EM, type Take } from "./Terminal";
import { at, color, easeIn, easeInOut, easeOut, FPS, HEIGHT, linear, MARGIN, tween, WIDTH } from "./timeline";

/** Seconds 3.5 to 9: the command that reads the screen it is on. */
const Scan: React.FC = () => {
  const frame = useCurrentFrame();
  const [start, end] = [at(SCAN.start) + 6, at(VAULT.start)];
  if (frame < start || frame >= end + 10) return null;
  const y = tween(frame, [start, start + 13], [620, 0]);
  // The recording is slowed down while the program looks at the screen: from 0.85 to 1.35 seconds.
  const second = interpolate(frame / FPS, [0, SCAN.sweep, SCAN.found, LENGTH], [-SCAN.take, 2.525, 3.38, 3.38 + LENGTH - SCAN.found]);
  const line = light(frame);
  const veil = 0.2 - tween(frame, [at(SCAN.found), at(SCAN.found) + 8], [0, 0.2]);
  return (
    <>
      <TerminalWindow title="zsh" padding="26px 34px" style={{ position: "absolute", left: MARGIN, bottom: MARGIN, width: CARD.x - 2 * MARGIN + 8, height: 384, transform: `translateY(${y}px)` }}>
        <Terminal take={scan as unknown as Take} second={second} fontSize={65} lineHeight={1.45} rows={3} cols={25} cursor />
      </TerminalWindow>
      <div style={{ position: "absolute", left: 0, right: 0, top: 0, height: line, background: color.violet, opacity: veil }} />
      {line > 0 && line < HEIGHT && <div style={{ position: "absolute", left: 0, right: 0, top: line - 14, height: 14, background: color.violet }} />}
    </>
  );
};

const HINGE = { x: 1311, y: HEIGHT - MARGIN - 42 };
const SMALL = 270;
const OTHERS = ["AWS", "Google", "Stripe", "npm"];

/** Seconds 9 to 15: every account goes into one computer, and stays there. */
const Vault: React.FC = () => {
  const frame = useCurrentFrame();
  const [start, end] = [at(VAULT.start), at(VAULT.start + 6)];
  if (frame < start || frame >= end + 10) return null;
  const field = tween(frame, [start, start + 10], [HEIGHT, 0], easeInOut);
  const shut = tween(frame, [at(VAULT.shut) - 5, at(VAULT.shut)], [0, 1], easeIn) - tween(frame, [at(VAULT.open), at(VAULT.open) + 10], [0, 1]);
  const knock = tween(frame, [at(VAULT.shut), at(VAULT.shut) + 3], [0, 10], easeOut) - tween(frame, [at(VAULT.shut) + 3, at(VAULT.shut) + 12], [0, 10], easeOut);
  const rise = tween(frame, [start + 5, start + 20], [900, 0]);
  const top = HINGE.y + LID_TOP - cardSize(SMALL).height - 24;
  const winks = [...VAULT.drops, VAULT.wink].map((drop) => tween(frame, [at(drop), at(drop) + 3], [0, 1], linear) - tween(frame, [at(drop) + 5, at(drop) + 9], [0, 1], linear));

  const [second, third] = [at(VAULT.drops[1]) - 9, at(VAULT.shut) - 9];
  const fall = (drop: number) => tween(frame, [at(drop) - 6, at(drop) + 1], [0, cardSize(SMALL).height + 60], easeIn);
  const move = tween(frame, [start + 6, start + 20], [0, 1], easeInOut);
  const between = (a: number, b: number) => a + (b - a) * move;
  const first = { size: between(QR, SMALL), x: between(CARD.x, HINGE.x - cardSize(SMALL).width / 2), y: between(CARD.y, top) };

  return (
    <>
      <AbsoluteFill style={{ top: field, background: color.violet }} />
      <div style={{ position: "absolute", left: MARGIN, top: MARGIN, color: color.ink }}>
        <Caption lines={["On your", "computer."]} from={start + 9} to={second} size={160} />
      </div>
      <div style={{ position: "absolute", left: MARGIN, top: MARGIN, color: color.ink }}>
        <Caption lines={["All in one", "vault."]} from={second + 6} to={third} size={160} />
      </div>
      <div style={{ position: "absolute", left: MARGIN, top: MARGIN, color: color.ink }}>
        <Caption lines={["Keep it", "forever."]} from={third + 6} size={160} />
      </div>
      {frame < at(VAULT.drops[0]) + 2 && (
        <div style={{ position: "absolute", left: first.x, top: first.y + fall(VAULT.drops[0]) }}>
          <Card issuer="GitHub" size={first.size} />
        </div>
      )}
      {OTHERS.map((issuer, i) => {
        const drop = VAULT.drops[i + 1];
        if (frame < at(drop) - 14 || frame > at(drop) + 2) return null;
        const y = tween(frame, [at(drop) - 14, at(drop) - 9], [-600, 0]) + fall(drop);
        return (
          <div key={issuer} style={{ position: "absolute", left: HINGE.x - cardSize(SMALL).width / 2, top: top + y }}>
            <Card issuer={issuer} size={SMALL} />
          </div>
        );
      })}
      <Laptop x={HINGE.x} y={HINGE.y + rise + knock} shut={shut}>
        <SirWink size={270} face={color.surface} closed={Math.max(0, ...winks)} />
      </Laptop>
    </>
  );
};

const COLUMN = 32;

/** Seconds 17 to 25.5: three places to take the code from. */
const Codes: React.FC = () => {
  const frame = useCurrentFrame();
  const second = frame / FPS;
  const [start, screen, tray, end] = [at(SHELL.start), at(SCREEN.start), at(TRAY.start), at(SIGNED.start)];
  if (frame < start || frame >= end + 10) return null;
  const shellSecond = second - SHELL.take;
  const close = tween(frame, [at(SHELL.close), at(SHELL.close) + 12], [0, 1], easeInOut);
  const enter = (from: number) => tween(frame, [from, from + 12], [700, 0]);
  const leave = (to: number) => tween(frame, [to - 7, to], [0, 1], easeIn);
  return (
    <AbsoluteFill style={{ background: color.ink, color: color.violet }}>
      <div style={{ position: "absolute", left: MARGIN, top: MARGIN }}>
        <Caption lines={["In your shell."]} from={start + 4} to={at(SHELL.close)} size={190} />
      </div>
      <div style={{ position: "absolute", left: MARGIN, top: MARGIN + 20 }}>
        <Caption lines={["In a full-screen terminal."]} from={screen} to={tray - 6} size={144} />
      </div>
      {frame < screen && (
        <div style={{ position: "absolute", left: MARGIN, top: 400, transform: `translateY(${close * -591 + leave(screen) * 1200}px) scale(${1 + close * 0.9})`, transformOrigin: "0 0" }}>
          <Terminal take={shell as unknown as Take} second={shellSecond} fontSize={104} lineHeight={1.42} rows={4} cols={28} cursor />
        </div>
      )}
      {frame >= screen && frame < tray && (
        <div style={{ position: "absolute", left: 0, right: 0, top: 410, height: 600, overflow: "hidden", transform: `translateY(${enter(screen) + leave(tray) * 800}px)` }}>
          <div style={{ position: "absolute", left: WIDTH / 2 - 35 * COLUMN, top: -2 * 65 }}>
            <Terminal take={tui as unknown as Take} second={15.1 + second - SCREEN.start} fontSize={COLUMN / WIDTH_OF_EM} rows={10} />
          </div>
        </div>
      )}
      {frame >= tray && <Tray />}
    </AbsoluteFill>
  );
};

/** The second of the code at a second of the film, in the app. */
const life = (time: number) => 17 + time - TRAY.start;

/** What the app showed, and since when: a search, the pointer on the code, a click. */
const PICTURES: [number, string][] = [
  [17, "list-17"],
  [18, "list-18"],
  [life(TRAY.type[0]), "search-g"],
  [life(TRAY.type[1]), "search-gi"],
  [life(TRAY.type[2]), "search-git"],
  [life(TRAY.type[3]), "search-gith"],
  [life(TRAY.click) - 0.3, "hover-19"],
  [life(TRAY.click), "copied-19"],
  [20, "copied-20"],
];
const picture = (second: number) => PICTURES.filter(([from]) => second >= from).pop()![1];

const Tray: React.FC = () => {
  const frame = useCurrentFrame();
  const [menu, scale] = [2.9, 2.9];
  const second = life(frame / FPS);
  const icon = { x: WIDTH - TRAY_FROM_RIGHT * menu, y: 13 * menu };
  const left = icon.x - 160 * scale;
  const top = 26 * menu + 16;
  const drop = tween(frame, [at(TRAY.open), at(TRAY.open) + 9], [0, 1]);
  const code = { x: left + 270 * scale, y: top + 143 * scale };
  const path = (from: number, over: number, to: number) =>
    interpolate(frame, [at(TRAY.start), at(TRAY.open) - 2, at(TRAY.type[3]), at(TRAY.click) - 8], [from, over, over, to], {
      easing: easeInOut,
      extrapolateLeft: "clamp",
      extrapolateRight: "clamp",
    });
  // The camera goes to the search and the account, then to what the app says at its foot once the code is copied.
  const close = tween(frame, [at(TRAY.close), at(TRAY.close) + 14], [0, 1], easeInOut);
  const down = tween(frame, [at(TRAY.copied), at(TRAY.copied) + 11], [0, 1], easeInOut);
  const zoom = 1 + close * 1.2;
  const look = { x: icon.x, y: top + (126 + down * (438.5 - 126)) * scale };
  const x = look.x + (WIDTH / 2 - look.x) * close - look.x * zoom;
  const y = look.y + (HEIGHT / 2 - look.y) * close - look.y * zoom;
  const pressed = [TRAY.open, TRAY.click].some((click) => frame >= at(click) - 2 && frame < at(click) + 3);
  return (
    <>
      <div style={{ position: "absolute", left: MARGIN, top: 150 }}>
        <Caption lines={["In your", "menu bar."]} from={at(TRAY.start)} to={at(TRAY.close)} size={162} />
      </div>
      <div style={{ position: "absolute", inset: 0, transform: `translate(${x}px, ${y}px) scale(${zoom})`, transformOrigin: "0 0" }}>
        <MenuBar scale={menu} pressed={frame >= at(TRAY.open)} time="10:54 PM" style={{ position: "absolute", left: 0, right: 0, top: tween(frame, [at(TRAY.start), at(TRAY.start) + 9], [-90, 0]) }} />
        {drop > 0 && (
          <App
            picture={picture(second)}
            left={30 - second}
            scale={scale}
            style={{ position: "absolute", left, top, clipPath: `inset(-4px -4px ${(1 - drop) * 100}% -4px round 32px)`, transform: `translateY(${(1 - drop) * -30}px)` }}
          />
        )}
        <Pointer x={path(1000, icon.x, code.x)} y={path(1180, icon.y, code.y)} size={76 - close * 26} pressed={pressed} />
      </div>
    </>
  );
};

/** The end: the promise, and where to get it. */
const End: React.FC = () => {
  const frame = useCurrentFrame();
  const start = at(END.start);
  if (frame < start) return null;
  const rise = tween(frame, [start, start + 16], [900, 0]);
  const wink = tween(frame, [at(END.wink), at(END.wink) + 4], [0, 1], easeInOut) - tween(frame, [at(END.wink) + 27, at(END.wink) + 32], [0, 1], easeInOut);
  const details = tween(frame, [start + 14, start + 26], [1, 0]);
  return (
    <AbsoluteFill style={{ background: color.violet, color: color.ink }}>
      <div style={{ position: "absolute", left: MARGIN, top: 96 }}>
        <Caption lines={["Leave your", "phone in your", "pocket."]} from={start} size={172} />
      </div>
      <div style={{ position: "absolute", left: MARGIN, bottom: 72, transform: `translateY(${details * 60}px)`, opacity: 1 - details }}>
        <div style={heavy(84)}>tofa.stratif.io</div>
        <div style={{ ...heavy(42), fontWeight: 700, letterSpacing: "-0.015em", marginTop: 14 }}>Free and open source, for macOS and Linux.</div>
      </div>
      <div style={{ position: "absolute", right: 84, bottom: 84 - rise }}>
        <SirWink size={590} face={color.violet} closed={wink} />
      </div>
    </AbsoluteFill>
  );
};

export const Film: React.FC = () => (
  <AbsoluteFill style={{ background: color.ink }}>
    <End />
    <SetUp />
    <Scan />
    <Vault />
    <Codes />
    <SignIn />
    <Audio src={staticFile("film/soundtrack.wav")} />
  </AbsoluteFill>
);
