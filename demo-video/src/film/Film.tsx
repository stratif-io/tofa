import React from "react";
import { AbsoluteFill, Audio, interpolate, staticFile, useCurrentFrame } from "remotion";
import { BlockCode, BLOCK_RATIO, CODE_COLUMNS, ROWS } from "./Blocks";
import { Caption } from "./Caption";
import { Field, OnField } from "./Field";
import { font } from "./fonts";
import { CodeBoxes, Hook } from "./Hook";
import { App, MenuBar, Pointer, TRAY_FROM_RIGHT } from "./MenuBar";
import { SirWink } from "./SirWink";
import shell from "./takes/shell.json";
import tui from "./takes/tui.json";
import watch from "./takes/watch.json";
import { Terminal, TerminalWindow, type Take } from "./Terminal";
import {
  at,
  BIRTH,
  CODE,
  color,
  easeIn,
  easeInOut,
  easeOut,
  FLIP,
  HEIGHT,
  MARGIN,
  NEXT_CODE,
  secondOf,
  tween,
  WIDTH,
} from "./timeline";

const FULL = WIDTH - 2 * MARGIN;
const CODE_HEIGHT = (FULL * ROWS * BLOCK_RATIO) / CODE_COLUMNS;

/** Where the pictures of the app have their time bar, in points. */
const BAR = { x: 12, y: 105, width: 296 };

/** Second 0: the code is born. */
const Birth: React.FC = () => {
  const frame = useCurrentFrame();
  const end = at(1.5);
  if (frame < BIRTH || frame >= end + 8) return null;
  const leave = tween(frame, [end, end + 8], [0, 1], easeIn);
  return (
    <OnField>
      <div style={{ position: "absolute", left: MARGIN, top: 150 }}>
        <Caption lines={["This code lives", "for thirty seconds."]} from={BIRTH + 4} to={end - 6} size={168} />
      </div>
      <div style={{ position: "absolute", left: MARGIN, bottom: MARGIN - leave * (CODE_HEIGHT + 100) }}>
        <BlockCode code={CODE} width={FULL} reveal={tween(frame, [BIRTH + 2, BIRTH + 16], [0, 1], (t) => t)} />
      </div>
    </OnField>
  );
};

/** Seconds 1.5 to 8.2: one command, then the same inside another. */
const InTheShell: React.FC = () => {
  const frame = useCurrentFrame();
  const second = secondOf(frame);
  const [start, end] = [at(1.5), at(8.2)];
  if (frame < start || frame >= end + 8) return null;
  const enter = tween(frame, [start, start + 14], [1, 0], easeOut);
  const leave = tween(frame, [end, end + 8], [0, 1], easeIn);
  const form = [at(4.0), at(5.35)];
  const formY = tween(frame, [form[0], form[0] + 12], [620, 0], easeOut) + tween(frame, [form[1], form[1] + 8], [0, 620], easeIn);
  const pasted = frame >= at(4.5);
  const signedIn = tween(frame, [at(4.8), at(4.8) + 8], [0, 1], easeOut);
  // The camera goes to the line that matters, and back.
  const close = tween(frame, [at(3.2), at(3.5)], [0, 1], easeInOut) - tween(frame, [at(4.9), at(5.3)], [0, 1], easeInOut);
  return (
    <>
      <OnField>
        <div style={{ position: "absolute", left: MARGIN, top: 56 }}>
          <Caption lines={["In your shell."]} from={start + 4} to={at(5.3)} size={156} />
        </div>
        <div style={{ position: "absolute", left: MARGIN, top: 56 }}>
          <Caption lines={["Inside your scripts."]} from={at(5.5)} to={end} size={156} />
        </div>
      </OnField>
      <div style={{ position: "absolute", left: MARGIN, top: 270, transform: `translateY(${enter * 860 - leave * 1300}px)` }}>
        <TerminalWindow title="zsh" padding="30px 38px" style={{ width: FULL, height: HEIGHT - 270 - MARGIN }}>
          <div style={{ transform: `translateY(${close * -176}px) scale(${1 + close * 0.7})`, transformOrigin: "0 0" }}>
            <Terminal take={shell as unknown as Take} second={second} fontSize={62} lineHeight={1.4} rows={7} cols={46} cursor />
          </div>
        </TerminalWindow>
      </div>
      {frame >= form[0] && frame < form[1] + 10 && (
        <div
          style={{
            position: "absolute",
            right: MARGIN + 36,
            bottom: MARGIN + 36,
            background: color.paper,
            color: color.ink,
            padding: "40px 44px 44px",
            transform: `translateY(${formY}px)`,
          }}
        >
          <div style={{ font: `900 56px/1 ${font.sans}`, letterSpacing: "-0.035em", height: 64, marginBottom: 26, overflow: "hidden" }}>
            <div style={{ transform: `translateY(${-signedIn * 64}px)` }}>
              <div style={{ height: 64 }}>Enter your code</div>
              <div style={{ height: 64, color: "#166534" }}>Signed in.</div>
            </div>
          </div>
          <CodeBoxes
            size={118}
            digits={pasted ? CODE : ""}
            caret={frame % 15 < 9}
            line={signedIn > 0.5 ? "#166534" : color.ink}
            ink={signedIn > 0.5 ? "#166534" : color.ink}
          />
        </div>
      )}
    </>
  );
};

/** Seconds 8.2 to 18: the interface, from the lock to the code in blocks. */
const InFullScreen: React.FC = () => {
  const frame = useCurrentFrame();
  const second = secondOf(frame);
  const [start, end] = [at(8.2), at(18)];
  if (frame < start || frame >= end + 8) return null;
  const enter = tween(frame, [start, start + 14], [1, 0], easeOut);
  const leave = tween(frame, [end, end + 8], [0, 1], easeIn);
  const close = tween(frame, [at(15), at(15.5)], [0, 1], easeInOut);
  const slow = tween(frame, [at(15.5), at(18)], [0, 0.05], (t) => t);
  return (
    <>
      <OnField>
        <div style={{ position: "absolute", left: MARGIN, top: 56 }}>
          <Caption lines={["In a full-screen terminal."]} from={start + 4} to={at(14.9)} size={148} />
        </div>
      </OnField>
      <div
        style={{
          position: "absolute",
          left: MARGIN,
          top: 256,
          transform: `translateY(${enter * 860 - leave * 1500}px) translateY(${close * -118}px) scale(${1 + close * 0.34 + slow})`,
          transformOrigin: `${FULL / 2}px 330px`,
        }}
      >
        <TerminalWindow title="tofa" padding="18px 32px 28px" style={{ width: FULL }}>
          <Terminal take={tui as unknown as Take} second={second} fontSize={40} />
        </TerminalWindow>
      </div>
    </>
  );
};

function appPicture(second: number): string {
  if (second < 20) return `list-${Math.max(18, Math.floor(second))}`;
  if (second < 20.2) return "search-g-20";
  if (second < 20.4) return "search-gi-20";
  if (second < 21) return "search-git-20";
  if (second < 21.6) return "search-git-21";
  if (second < 22) return "hover-22";
  if (second < 22.4) return "copied-22";
  if (second < 23) return "copied-22.4";
  if (second < 24) return "copied-23";
  return "hover-24";
}

/** Seconds 18 to 24.5: a click in the menu bar. */
const InTheMenuBar: React.FC = () => {
  const frame = useCurrentFrame();
  const second = secondOf(frame);
  const [start, end] = [at(18), at(24.5)];
  if (frame < start || frame >= end + 6) return null;
  const opened = at(18.9);
  const drop = tween(frame, [opened, opened + 9], [0, 1], easeOut);
  const bar = tween(frame, [start, start + 10], [-90, 0], easeOut);
  const leave = tween(frame, [end, end + 6], [0, 1], easeIn);
  const scale = 1.94;
  const menu = 2.6;
  const icon = { x: WIDTH - TRAY_FROM_RIGHT * menu, y: 40 };
  const [right, top] = [WIDTH - icon.x - 160 * scale, 26 * menu + 14];
  const code = { x: WIDTH - right - 100, y: top + 146 * scale };
  const x = interpolate(frame, [start, at(18.8), at(20.9), at(21.6)], [1180, icon.x, icon.x + 40, code.x], {
    easing: easeInOut,
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const y = interpolate(frame, [start, at(18.8), at(20.9), at(21.6)], [1180, icon.y, 560, code.y], {
    easing: easeInOut,
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const pressed = (frame >= at(18.85) && frame < at(19)) || (frame >= at(21.95) && frame < at(22.1));
  return (
    <AbsoluteFill style={{ transform: `translateY(${leave * -HEIGHT}px)` }}>
      <OnField>
        <div style={{ position: "absolute", left: MARGIN, top: 392 }}>
          <Caption lines={["In your", "menu bar."]} from={start + 6} size={206} />
        </div>
      </OnField>
      <MenuBar
        scale={menu}
        pressed={frame >= opened}
        time="10:54 PM"
        style={{ position: "absolute", left: 0, right: 0, top: bar }}
      />
      {frame >= opened && (
        <App
          picture={appPicture(second)}
          frame={frame}
          scale={scale}
          bar={BAR}
          style={{
            position: "absolute",
            right,
            top,
            clipPath: `inset(-4px -4px ${(1 - drop) * 100}% -4px round 24px)`,
            transform: `translateY(${(1 - drop) * -30}px)`,
          }}
        />
      )}
      <Pointer x={x} y={y} pressed={pressed} />
    </AbsoluteFill>
  );
};

/** Seconds 24.5 to 26.5: what the end is about to show. */
const SameCode: React.FC = () => {
  const frame = useCurrentFrame();
  const [start, end] = [at(24.5) + 4, at(26.4)];
  if (frame < start || frame >= end + 6) return null;
  return (
    <OnField>
      <div style={{ position: "absolute", left: MARGIN, top: 300 }}>
        <Caption lines={["Same code.", "Same second."]} from={start} to={end} size={262} />
      </div>
    </OnField>
  );
};

/** Seconds 26.5 to 32: the three at once, and the moment they all change. */
const Together: React.FC = () => {
  const frame = useCurrentFrame();
  const second = secondOf(frame);
  const [start, end] = [at(26.5), at(32)];
  if (frame < start || frame >= end + 8) return null;
  const enter = (delay: number) => tween(frame, [start + delay, start + delay + 12], [1, 0], easeOut);
  const leave = tween(frame, [end, end + 8], [0, 1], easeIn);
  const bump = 1 + 0.018 * (tween(frame, [FLIP, FLIP + 2], [0, 1], (t) => t) - tween(frame, [FLIP + 2, FLIP + 14], [0, 1], easeOut));
  // Both terminals drew the new code a tenth of a second after it was born.
  const drawn = second >= 29.97 ? second + 0.15 : second;
  const left = 1090;
  return (
    <AbsoluteFill style={{ transform: `translateY(${leave * -HEIGHT}px) scale(${bump})` }}>
      <div style={{ position: "absolute", left: MARGIN, top: 56, transform: `translateX(${enter(0) * -1300}px)` }}>
        <TerminalWindow title="zsh" bar={42} padding="16px 24px" style={{ width: left }}>
          <Terminal take={watch as unknown as Take} second={drawn} fontSize={31} rows={4} />
        </TerminalWindow>
      </div>
      <div style={{ position: "absolute", left: MARGIN, top: 318, transform: `translateY(${enter(3) * 900}px)` }}>
        <TerminalWindow title="tofa" bar={42} padding="4px 12px 10px" style={{ width: left, height: HEIGHT - 318 - 56 }}>
          <Terminal take={tui as unknown as Take} second={drawn} fontSize={24.6} />
        </TerminalWindow>
      </div>
      <div style={{ position: "absolute", right: MARGIN, top: 56, width: WIDTH - 3 * MARGIN - left + 24, transform: `translateX(${enter(6) * 900}px)` }}>
        <MenuBar scale={2.1} pressed time="10:54 PM" closed={second >= 30.5 && second < 31 ? 1 : 0} style={{ borderRadius: 10 }} />
        <App picture={`list-${Math.min(34, Math.floor(second))}`} frame={frame} scale={1.86} bar={BAR} style={{ marginTop: 14, marginLeft: "auto", marginRight: "auto" }} />
      </div>
    </AbsoluteFill>
  );
};

/** The end: the promise, and where to get it. */
const End: React.FC = () => {
  const frame = useCurrentFrame();
  const start = at(32) + 4;
  if (frame < start) return null;
  const rise = tween(frame, [start, start + 16], [1, 0], easeOut);
  const wink = tween(frame, [at(33.5), at(33.5) + 4], [0, 1], easeInOut) - tween(frame, [at(34.4), at(34.4) + 5], [0, 1], easeInOut);
  const details = tween(frame, [start + 14, start + 26], [1, 0], easeOut);
  return (
    <OnField>
      <div style={{ position: "absolute", left: MARGIN, top: 96 }}>
        <Caption lines={["Leave your", "phone in your", "pocket."]} from={start} size={172} />
      </div>
      <div
        style={{
          position: "absolute",
          left: MARGIN,
          bottom: 72,
          fontFamily: font.sans,
          transform: `translateY(${details * 60}px)`,
          opacity: 1 - details,
        }}
      >
        <div style={{ fontSize: 84, fontWeight: 900, letterSpacing: "-0.04em", lineHeight: 1.1 }}>tofa.stratif.io</div>
        <div style={{ fontSize: 42, fontWeight: 700, letterSpacing: "-0.015em", marginTop: 6 }}>
          Free and open source, for macOS and Linux.
        </div>
      </div>
      <Face rise={rise} wink={wink} />
    </OnField>
  );
};

/** Sir Wink takes the colour of the text; his face, that of what is behind. */
const Face: React.FC<{ rise: number; wink: number }> = ({ rise, wink }) => (
  <div style={{ position: "absolute", right: 84, bottom: 84 - rise * 900 }}>
    <SirWink size={590} face="var(--behind)" closed={wink} />
  </div>
);

export const Film: React.FC = () => (
  <AbsoluteFill style={{ background: color.ink }}>
    <Field />
    <Birth />
    <InTheShell />
    <InFullScreen />
    <InTheMenuBar />
    <SameCode />
    <Together />
    <End />
    <Hook />
    <Audio src={staticFile("film/soundtrack.wav")} />
  </AbsoluteFill>
);

export { NEXT_CODE };
