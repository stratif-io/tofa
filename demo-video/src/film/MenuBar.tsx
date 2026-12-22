import React from "react";
import { Img, staticFile } from "remotion";
import { font } from "./fonts";
import { SirWink } from "./SirWink";
import { color, secondsLeft, urgency } from "./timeline";

const [PADDING, SPACE, CLOCK, WIFI, BATTERY, TRAY] = [14, 14, 66, 17, 25, 31];
/** From the right end of the menu bar to the middle of Sir Wink, in points. */
export const TRAY_FROM_RIGHT = PADDING + CLOCK + SPACE + WIFI + SPACE + BATTERY + SPACE + TRAY / 2;

/** The right end of the menu bar of macOS, with TOFA in it. `scale` 1 is its real size. */
export const MenuBar: React.FC<{
  scale: number;
  pressed?: boolean;
  closed?: number;
  style?: React.CSSProperties;
  time: string;
}> = ({ scale, pressed = false, closed = 0, style, time }) => (
    <div
      style={{
        height: 26 * scale,
        display: "flex",
        alignItems: "center",
        justifyContent: "flex-end",
        gap: SPACE * scale,
        padding: `0 ${PADDING * scale}px`,
        background: color.surface,
        color: "#fff",
        font: `500 ${13.5 * scale}px ${font.sans}`,
        ...style,
      }}
    >
      <span
        style={{
          display: "grid",
          placeItems: "center",
          height: 22 * scale,
          width: TRAY * scale,
          borderRadius: 5 * scale,
          background: pressed ? "rgba(255,255,255,.22)" : "transparent",
        }}
      >
        <SirWink size={14.5 * scale} face={color.surface} closed={closed} />
      </span>
      <svg width={BATTERY * scale} height={(BATTERY * scale * 14) / 29} viewBox="0 0 29 14">
        <rect x={0.7} y={0.7} width={24.6} height={12.6} rx={4} fill="none" stroke="currentColor" strokeWidth={1.4} opacity={0.6} />
        <rect x={2.6} y={2.6} width={18} height={8.8} rx={2.4} fill="currentColor" />
        <path d="M27 4.7v4.6c1.2-.4 1.7-1.3 1.7-2.3s-.5-1.9-1.7-2.3z" fill="currentColor" opacity={0.6} />
      </svg>
      <svg width={WIFI * scale} height={WIFI * scale * 0.75} viewBox="0 0 20 15" fill="none" stroke="currentColor" strokeWidth={2.3} strokeLinecap="round">
        <path d="M1.5 5.2C6.2.9 13.8.9 18.5 5.2M4.6 8.7c3-2.7 7.8-2.7 10.8 0" />
        <circle cx={10} cy={12.7} r={1.1} fill="currentColor" stroke="none" />
      </svg>
      <span style={{ width: CLOCK * scale, textAlign: "right", whiteSpace: "nowrap" }}>{time}</span>
    </div>
);

/** The pictures of the app that were taken at each second. See scripts/film/app.mjs. */
export const App: React.FC<{
  picture: string;
  frame: number;
  scale: number;
  /** Where the time bar lies in the picture, in points: the film moves it. */
  bar: { x: number; y: number; width: number };
  style?: React.CSSProperties;
}> = ({ picture, frame, scale, bar, style }) => {
  const left = secondsLeft(frame);
  return (
    <div
      style={{
        position: "relative",
        width: 320 * scale,
        height: 480 * scale,
        borderRadius: 11 * scale,
        overflow: "hidden",
        outline: `2px solid ${color.border}`,
        ...style,
      }}
    >
      <Img src={staticFile(`film/app/${picture}.webp`)} style={{ width: "100%", height: "100%", display: "block" }} />
      <div
        style={{
          position: "absolute",
          left: bar.x * scale,
          top: bar.y * scale,
          width: (bar.width * scale * left) / 30,
          height: 2 * scale,
          background: urgency(left),
        }}
      />
    </div>
  );
};

/** The arrow of macOS. Its tip is at the origin. */
export const Pointer: React.FC<{ x: number; y: number; size?: number; pressed?: boolean }> = ({
  x,
  y,
  size = 58,
  pressed = false,
}) => (
  <svg
    width={size}
    height={size * 1.45}
    viewBox="0 0 22 32"
    style={{ position: "absolute", left: x, top: y, transform: `scale(${pressed ? 0.86 : 1})`, transformOrigin: "0 0" }}
  >
    <path d="M2 2v22.5l5.4-5 3.6 8.5 4.2-1.8-3.6-8.3h7.4z" fill="#0a0a12" stroke="#fff" strokeWidth={2} strokeLinejoin="round" />
  </svg>
);
