import React from "react";
import { AbsoluteFill, useCurrentFrame } from "remotion";
import { Caption, heavy, LEADING } from "./Caption";
import { Card, cardSize, EDGE, Qr } from "./Qr";
import { ASK, PAGE, SCAN, SIGNED, VAULT } from "./script";
import { at, CODE, color, easeIn, easeInOut, easeOut, HEIGHT, linear, MARGIN, tween, WIDTH } from "./timeline";

/** The QR code of the site, and the card that it becomes. */
export const QR = 600;
export const CARD = { x: WIDTH - MARGIN - cardSize(QR).width, y: (HEIGHT - cardSize(QR).height) / 2 };

const FIRST_LINE = 196;
const LAST_LINE = FIRST_LINE + 3 * 172 * LEADING;

/** Where the light of the scan is, from the top of the screen to its bottom. */
export const light = (frame: number) => tween(frame, [at(SCAN.sweep), at(SCAN.found)], [0, HEIGHT], easeInOut);

/** Seconds 0 to 9: what every site asks, and the computer that does it. */
export const SetUp: React.FC = () => {
  const frame = useCurrentFrame();
  if (frame >= at(VAULT.start) + 10) return null;
  const read = Math.min(1, Math.max(0, (light(frame) - CARD.y) / cardSize(QR).height));
  const [swap, leave] = [at(PAGE.computer), at(SCAN.start)];
  const mark = tween(frame, [swap + 2, swap + 11], [0, 1]) - tween(frame, [leave, leave + 6], [0, 1], easeIn);
  return (
    <AbsoluteFill style={{ background: color.paper, color: color.ink }}>
      <div style={{ position: "absolute", left: CARD.x + QR * EDGE, top: CARD.y + QR * EDGE }}>
        <Qr issuer="GitHub" size={QR} />
      </div>
      <div style={{ position: "absolute", left: CARD.x, top: CARD.y, clipPath: `inset(0 0 ${(1 - read) * 100}% 0)` }}>
        <Card issuer="GitHub" size={QR} />
      </div>
      <div style={{ position: "absolute", left: 0, top: LAST_LINE, width: MARGIN + 860, height: 172, background: color.violet, transform: `scaleX(${mark})`, transformOrigin: "0 0" }} />
      <div style={{ position: "absolute", left: MARGIN, top: FIRST_LINE }}>
        <Caption lines={["Turn on 2FA.", "Scan this", "with your"]} from={0} to={leave} size={172} />
      </div>
      <div style={{ position: "absolute", left: MARGIN, top: LAST_LINE }}>
        <Caption lines={["phone."]} from={10} to={swap} size={172} />
      </div>
      <div style={{ position: "absolute", left: MARGIN, top: LAST_LINE }}>
        <Caption lines={["computer."]} from={swap + 3} to={leave} size={172} />
      </div>
      <div style={{ position: "absolute", left: MARGIN, top: MARGIN }}>
        <Caption lines={["Scan it", "once."]} from={leave + 7} size={230} />
      </div>
    </AbsoluteFill>
  );
};

/** The six boxes that every sign-in shows. */
const Boxes: React.FC<{ shown: number; size: number; caret: boolean; line: string }> = ({ shown, size, caret, line }) => (
  <div style={{ display: "flex", gap: size * 0.16 }}>
    {[...CODE].map((digit, i) => (
      <div
        key={i}
        style={{
          width: size,
          height: size * 1.24,
          boxSizing: "border-box",
          marginLeft: i === 3 ? size * 0.3 : 0,
          border: `${size * 0.035}px solid ${line}`,
          display: "grid",
          placeItems: "center",
          ...heavy(size * 0.86),
          letterSpacing: 0,
          color: line,
        }}
      >
        {i < shown ? digit : i === 0 && caret ? <span style={{ width: size * 0.05, height: size * 0.72, background: line }} /> : null}
      </div>
    ))}
  </div>
);

/** The keys that paste. */
const Paste: React.FC<{ down: boolean }> = ({ down }) => (
  <div style={{ display: "flex", gap: 22, transform: `scale(${down ? 0.93 : 1})` }}>
    {[
      <svg key="command" width={104} height={104} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2.9}>
        <path d="M9 9H6.2A2.8 2.8 0 1 1 9 6.2V17.8A2.8 2.8 0 1 1 6.2 15H17.8A2.8 2.8 0 1 1 15 17.8V6.2A2.8 2.8 0 1 1 17.8 9Z" />
      </svg>,
      "V",
    ].map((key, i) => (
      <div key={i} style={{ width: 196, height: 196, borderRadius: 42, display: "grid", placeItems: "center", ...heavy(124), letterSpacing: 0, background: down ? color.violet : color.ink, color: down ? color.ink : color.paper }}>
        {key}
      </div>
    ))}
  </div>
);

/** The site again, another day: it asks for the code, goes up, and comes back to receive it. */
export const SignIn: React.FC = () => {
  const frame = useCurrentFrame();
  const [start, out, back, end] = [at(ASK.start), at(ASK.start + 2), at(SIGNED.start), at(SIGNED.start + 2.5)];
  if (frame < start || frame >= end + 8 || (frame >= out + 9 && frame < back)) return null;
  const y = tween(frame, [start, start + 10], [HEIGHT, 0], easeOut)
    - tween(frame, [out, out + 9], [0, HEIGHT], easeIn)
    + (frame >= back ? tween(frame, [back, back + 10], [0, HEIGHT], easeOut) : 0)
    - tween(frame, [end, end + 8], [0, HEIGHT], easeIn);
  const shown = Math.floor(tween(frame, [at(SIGNED.paste), at(SIGNED.paste) + 5], [0, 6], linear));
  const done = tween(frame, [at(SIGNED.done), at(SIGNED.done) + 9], [0, 1], easeOut);
  const line = done > 0.4 ? color.green : color.ink;
  return (
    <AbsoluteFill style={{ background: color.paper, color: color.ink, padding: MARGIN, justifyContent: "center", gap: 84, transform: `translateY(${y}px)` }}>
      <div style={{ ...heavy(206), height: 440, overflow: "hidden", position: "relative" }}>
        <div style={{ transform: `translateY(${done * -110}%)` }}>
          Enter your
          <br />
          6-digit code.
          {frame >= back && (
            <div style={{ position: "absolute", right: 0, top: 200 }}>
              <Paste down={frame >= at(SIGNED.paste) - 2 && frame < at(SIGNED.paste) + 7} />
            </div>
          )}
        </div>
        <div style={{ ...heavy(350), position: "absolute", left: -12, top: 0, color: color.green, transform: `translateY(${(1 - done) * 125}%)` }}>Signed in.</div>
      </div>
      <Boxes size={262} shown={frame >= back ? shown : 0} caret={frame % 15 < 9} line={line} />
    </AbsoluteFill>
  );
};
