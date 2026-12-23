import React from "react";

/** Sir Wink. `closed` goes from 0 (right eye open) to 1 (winking). */
export const SirWink: React.FC<{ size: number; face: string; closed?: number }> = ({
  size,
  face,
  closed = 1,
}) => (
  <svg width={size} height={(size * 108) / 92} viewBox="18 10 92 108" style={{ display: "block" }}>
    <path
      fill="currentColor"
      d="M64 14C78 14 92 18 102 22C104 23 106 25 106 28V60C106 86 90 104 66 114C65 114 63 114 62 114C38 104 22 86 22 60V28C22 25 24 23 26 22C36 18 50 14 64 14Z"
    />
    <rect x={40} y={46} width={18} height={18} rx={3} fill={face} />
    <rect x={46} y={52} width={6} height={6} rx={1} fill="currentColor" />
    {closed < 1 && (
      <g transform={`translate(0 ${55 * closed}) scale(1 ${1 - closed})`}>
        <rect x={70} y={46} width={18} height={18} rx={3} fill={face} />
        <rect x={76} y={52} width={6} height={6} rx={1} fill="currentColor" />
      </g>
    )}
    {closed > 0.6 && (
      <path d="M70 56Q79 50 88 56" stroke={face} strokeWidth={4} fill="none" strokeLinecap="round" />
    )}
    <path d="M48 82Q64 94 80 82" stroke={face} strokeWidth={4} fill="none" strokeLinecap="round" />
  </svg>
);
