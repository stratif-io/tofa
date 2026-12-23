import React from "react";
import { encode } from "uqr";
import { ACCOUNTS } from "../../../landing/src/lib/demo";
import { font } from "./fonts";
import { color } from "./timeline";

const account = (issuer: string) => ACCOUNTS.find((one) => one.issuer === issuer)!;

/** What a site draws when 2FA is turned on. These are real, for the accounts of the demo vault. */
export const Qr: React.FC<{ issuer: string; size: number }> = ({ issuer, size }) => {
  const { name, secret } = account(issuer);
  const { data, size: cells } = encode(`otpauth://totp/${issuer}:${name}?secret=${secret}&issuer=${issuer}`, { ecc: "L", border: 0 });
  const dark = data.flatMap((row, y) => row.flatMap((on, x) => (on ? [`M${x} ${y}h1v1h-1z`] : [])));
  return (
    <svg width={size} height={size} viewBox={`0 0 ${cells} ${cells}`} shapeRendering="crispEdges" style={{ display: "block" }}>
      <path d={dark.join("")} fill="currentColor" />
    </svg>
  );
};

/** The card that TOFA makes of a QR code: its edges around it, and the name under it. */
export const EDGE = 0.085;
export const NAME = 0.26;
export const cardSize = (size: number) => ({ width: size * (1 + 2 * EDGE), height: size * (1 + 2 * EDGE + NAME) });

export const Card: React.FC<{ issuer: string; size: number }> = ({ issuer, size }) => (
  <div style={{ ...cardSize(size), padding: size * EDGE, background: color.ink, color: color.violet }}>
    <Qr issuer={issuer} size={size} />
    <div style={{ font: `900 ${size * 0.25}px/1 ${font.sans}`, letterSpacing: "-0.04em", marginTop: size * 0.06 }}>{issuer}</div>
  </div>
);
