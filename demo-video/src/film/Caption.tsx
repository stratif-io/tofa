import React from "react";
import { useCurrentFrame } from "remotion";
import { font } from "./fonts";
import { easeIn, easeOut, tween } from "./timeline";

/** A headline whose words come up one after the other, and leave together. */
export const Caption: React.FC<{
  lines: string[];
  from: number;
  to?: number;
  size?: number;
  style?: React.CSSProperties;
}> = ({ lines, from, to = Infinity, size = 132, style }) => {
  const frame = useCurrentFrame();
  if (frame < from || frame >= to + 6) return null;
  const leaving = Number.isFinite(to) ? tween(frame, [to, to + 6], [0, 1], easeIn) : 0;
  let word = 0;
  return (
    <div
      style={{
        fontFamily: font.sans,
        fontWeight: 900,
        fontSize: size,
        lineHeight: 0.98,
        letterSpacing: "-0.045em", wordSpacing: "0.08em",
        whiteSpace: "nowrap",
        ...style,
      }}
    >
      {lines.map((line) => (
        // The mask leaves room for what hangs below the line.
        <div key={line} style={{ overflow: "hidden", paddingBottom: size * 0.16, marginBottom: -size * 0.16 }}>
          {line.split(" ").map((text, i) => {
            const start = from + word++ * 2;
            const y = tween(frame, [start, start + 11], [112, 0], easeOut) - leaving * 112;
            return (
              <span key={i} style={{ display: "inline-block", transform: `translateY(${y}%)`, marginRight: "0.22em" }}>
                {text}
              </span>
            );
          })}
        </div>
      ))}
    </div>
  );
};
