import React from "react";
import { AbsoluteFill, useCurrentFrame } from "remotion";
import { font } from "./fonts";
import { BEAT, BIRTH, color, easeInOut, easeOut, MARGIN, tween } from "./timeline";

const EXCUSES = ["It’s in the kitchen.", "It’s in the car.", "It’s at 1%."];

/** The six boxes that every sign-in shows. */
export const CodeBoxes: React.FC<{
  digits?: string;
  size: number;
  caret?: boolean;
  line?: string;
  ink?: string;
}> = ({ digits = "", size, caret = false, line = color.ink, ink = color.ink }) => (
  <div style={{ display: "flex", gap: size * 0.16 }}>
    {[0, 1, 2, 3, 4, 5].map((i) => (
      <div
        key={i}
        style={{
          width: size,
          height: size * 1.24,
          marginLeft: i === 3 ? size * 0.3 : 0,
          border: `${Math.max(3, size * 0.035)}px solid ${line}`,
          display: "grid",
          placeItems: "center",
          font: `900 ${size * 0.86}px ${font.sans}`,
          letterSpacing: "-0.04em", wordSpacing: "0.08em",
          color: ink,
        }}
      >
        {digits[i] ?? (i === 0 && caret ? <span style={{ width: size * 0.05, height: size * 0.72, background: line }} /> : null)}
      </div>
    ))}
  </div>
);

/** The phone, always somewhere else. */
const Phone: React.FC<{ x: number; y: number; scale: number; turn: number; flat?: boolean }> = ({ x, y, scale, turn, flat }) => (
  <svg
    width={300}
    height={620}
    viewBox="0 0 300 620"
    style={{ position: "absolute", left: x, top: y, transform: `rotate(${turn}deg) scale(${scale})`, transformOrigin: "50% 50%" }}
  >
    <rect width={300} height={620} rx={46} fill={color.ink} />
    <rect x={14} y={14} width={272} height={592} rx={34} fill={flat ? color.ink : "#2a2a3a"} />
    {flat ? (
      <g>
        <rect x={82} y={272} width={122} height={64} rx={14} fill="none" stroke={color.red} strokeWidth={9} />
        <rect x={210} y={292} width={10} height={24} rx={4} fill={color.red} />
        <rect x={94} y={284} width={9} height={40} rx={3} fill={color.red} />
      </g>
    ) : (
      <g fill={color.paper}>
        {[0, 1, 2, 3, 4, 5].map((i) => (
          <rect key={i} x={40 + i * 30 + (i > 2 ? 14 : 0)} y={292} width={22} height={34} rx={4} />
        ))}
      </g>
    )}
  </svg>
);

/** Seconds 0 to 4: the thing everybody knows, and what to do about it. */
export const Hook: React.FC = () => {
  const frame = useCurrentFrame();
  if (frame >= BIRTH) return null;
  const leave = 5 * BEAT;
  if (frame >= leave) {
    const push = tween(frame, [leave, BIRTH], [1, 1.05], (t) => t);
    return (
      <AbsoluteFill style={{ background: color.ink, color: color.paper, justifyContent: "center", padding: `0 ${MARGIN}px` }}>
        <div style={{ font: `900 296px/0.86 ${font.sans}`, letterSpacing: "-0.055em", wordSpacing: "0.08em", transform: `scale(${push})`, transformOrigin: "0 50%" }}>
          Leave
          <br />
          it there.
        </div>
      </AbsoluteFill>
    );
  }
  const step = Math.floor(frame / BEAT) - 2;
  if (step >= 0) {
    const local = frame - (step + 2) * BEAT;
    const hit = tween(local, [0, 9], [0, 1], easeOut);
    const drive = 900 * (1 - hit) - 40 + local * 2;
    return (
      <AbsoluteFill style={{ background: color.paper, color: color.ink }}>
        {step === 0 && (
          <>
            <Phone x={1404} y={262 - 620 * (1 - hit)} scale={0.92} turn={90} />
            <svg width={300} height={260} viewBox="0 0 300 260" style={{ position: "absolute", left: 984, top: 454 }}>
              <path d="M20 0h170v200a54 54 0 0 1-54 54H74a54 54 0 0 1-54-54z" fill={color.ink} />
              <circle cx={196} cy={96} r={46} fill="none" stroke={color.ink} strokeWidth={26} />
            </svg>
            <div style={{ position: "absolute", left: 916, right: 0, top: 710, height: 44, background: color.ink }} />
          </>
        )}
        {step === 1 && (
          <div style={{ position: "absolute", left: 1010 + drive, top: 300 }}>
            <Phone x={270} y={-162} scale={0.6} turn={90} />
            <svg width={900} height={400} viewBox="0 0 900 400" style={{ position: "absolute", left: 0, top: 205 }}>
              <path d="M30 222C30 166 66 146 136 138L262 48C286 32 312 26 350 26H566C614 26 646 42 680 78L738 138C832 144 872 166 872 222V268H30z" fill={color.ink} />
              <path d="M292 132L364 74Q372 68 384 68H446V132zM478 68H560Q592 68 612 88L654 132H478z" fill={color.paper} />
              {[212, 694].map((x) => (
                <g key={x}>
                  <circle cx={x} cy={268} r={88} fill={color.paper} />
                  <circle cx={x} cy={268} r={70} fill={color.ink} />
                  <circle cx={x} cy={268} r={26} fill={color.paper} />
                </g>
              ))}
            </svg>
          </div>
        )}
        {step === 2 && <Phone x={1370} y={230} scale={1.1} turn={0} flat />}
        <div style={{ position: "absolute", left: MARGIN, top: 330, font: `900 200px/0.9 ${font.sans}`, letterSpacing: "-0.055em", wordSpacing: "0.08em", width: 1150 }}>
          {EXCUSES[step]}
        </div>
      </AbsoluteFill>
    );
  }
  const drift = tween(frame, [0, 2 * BEAT], [1, 1.03], (t) => t);
  const rise = tween(frame, [0, 10], [40, 0], easeInOut);
  return (
    <AbsoluteFill style={{ background: color.paper, color: color.ink, padding: MARGIN, justifyContent: "center", gap: 72 }}>
      <div style={{ font: `900 162px/0.92 ${font.sans}`, letterSpacing: "-0.05em", wordSpacing: "0.08em", transform: `translateY(${rise}px) scale(${drift})`, transformOrigin: "0 100%" }}>
        Enter the 6-digit code
        <br />
        from your phone.
      </div>
      <CodeBoxes size={252} caret={frame % BEAT < 9} />
    </AbsoluteFill>
  );
};
