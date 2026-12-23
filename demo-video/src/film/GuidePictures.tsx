import React from "react";
import { AbsoluteFill, useCurrentFrame } from "remotion";
import { encode } from "uqr";
import { blocks, digits, HALF, ROWS, TALL, toPath, WIDTH as LETTER } from "../../../landing/src/lib/blocks";
import { ACCOUNTS } from "../../../landing/src/lib/demo";
import { totp } from "../../../landing/src/lib/totp";
import { heavy } from "./Caption";
import { font } from "./fonts";
import { Laptop } from "./Laptop";
import { GUIDES } from "./pictures";
import { Card, cardSize, EDGE, Qr } from "./Qr";
import scan from "./takes/scan.json";
import tui from "./takes/tui.json";
import { Terminal, TerminalWindow, type Take } from "./Terminal";
import { color, MARGIN } from "./timeline";

/** The size of a picture: what a shared link shows is about twice as wide as high. */
export const PICTURE = { width: 1600, height: 840 };
const [ACROSS, DOWN] = [PICTURE.width - 2 * MARGIN, PICTURE.height - 2 * MARGIN];

/** The step of the film's code, 856 429. */
const STEP = 59932429;
const codeOf = (issuer: string) => totp(ACCOUNTS.find((one) => one.issuer === issuer)!.secret, STEP);

const place = (left: number, top: number, size: { width?: number; height?: number } = {}): React.CSSProperties => ({ position: "absolute", left, top, ...size });
/** The six digits of an account, in two halves. */
const halves = (issuer: string) => codeOf(issuer).replace(/(?=...$)/, " ");

/** Big letters as the terminal draws them, as high as asked. */
const Blocks: React.FC<{ text: string; height: number; style?: React.CSSProperties }> = ({ text, height, style }) => (
  <svg viewBox={`0 0 ${text.length * LETTER - 1} ${ROWS * TALL}`} height={height} shapeRendering="crispEdges" style={{ display: "block", ...style }}>
    <path d={blocks(text)} fill="currentColor" />
  </svg>
);

const Phone: React.FC<{ width: number; body: string; style?: React.CSSProperties; children: React.ReactNode }> = ({ width, body, style, children }) => (
  <div style={{ width, height: width * 2, boxSizing: "border-box", padding: width * 0.05, borderRadius: width * 0.16, background: body, ...style }}>
    <div style={{ height: "100%", borderRadius: width * 0.115, background: color.surface, overflow: "hidden" }}>{children}</div>
  </div>
);

const utf8 = (text: string) => [...new TextEncoder().encode(text)];
const base32 = (text: string) => {
  const bits = [...text].map((char) => "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567".indexOf(char).toString(2).padStart(5, "0")).join("");
  return bits.match(/.{8}/g)!.map((byte) => parseInt(byte, 2));
};
/** What Google Authenticator writes in its QR code: every account, as Protocol Buffers. */
const field = (number: number, bytes: number[]) => [(number << 3) | 2, bytes.length, ...bytes];
const transfer = () => {
  const accounts = ACCOUNTS.flatMap(({ issuer, name, secret }) =>
    field(1, [...field(1, base32(secret)), ...field(2, utf8(name)), ...field(3, utf8(issuer)), 0x20, 1, 0x28, 1, 0x30, 2]));
  const data = btoa(String.fromCharCode(...accounts, 0x10, 1, 0x18, 1, 0x20, 0, 0x28, 0));
  return `otpauth-migration://offline?data=${encodeURIComponent(data)}`;
};

/** The same six digits on the phone and on the Mac. */
const SameCode = () => (
  <AbsoluteFill style={{ background: color.violet, color: color.violet }}>
    <Phone width={340} body={color.ink} style={place(MARGIN, 80)}>
      {["GitHub", "npm", "AWS", "Google", "Stripe"].map((issuer, i) => (
        <div key={issuer} style={{ padding: "26px 24px 24px", background: i === 0 ? color.violet : undefined, color: i === 0 ? color.ink : color.muted }}>
          <div style={{ font: `700 26px/1.2 ${font.sans}` }}>{issuer}</div>
          <div style={{ ...heavy(63), letterSpacing: "-0.02em" }}>{halves(issuer)}</div>
        </div>
      ))}
    </Phone>
    <Laptop x={PICTURE.width - MARGIN - 545} y={718}>
      <Terminal take={tui as unknown as Take} second={20} fontSize={19} rows={20} />
    </Laptop>
  </AbsoluteFill>
);

/** One QR code on the phone, and all the accounts that it holds. */
const Transfer = () => {
  const { data, size } = encode(transfer(), { ecc: "L", border: 0 });
  return (
    <AbsoluteFill style={{ background: color.ink, color: color.violet }}>
      <Phone width={620} body={color.violet} style={place(MARGIN, MARGIN)}>
        <svg viewBox={`0 0 ${size} ${size}`} width={478} shapeRendering="crispEdges" style={{ display: "block", margin: "96px auto 0" }}>
          <path d={toPath(size, size, (x, y) => data[y][x])} fill={color.violet} />
        </svg>
      </Phone>
      <div style={{ ...place(780, MARGIN - 8), ...heavy(94) }}>{ACCOUNTS.map(({ issuer }) => <div key={issuer}>{issuer}</div>)}</div>
    </AbsoluteFill>
  );
};

/** A file whose secrets are noise, and become codes one after the other. */
const Decrypted = () => {
  const [issuers, open, row, high] = [["GitHub", "npm", "AWS", "Stripe", "Google"], 2, DOWN / 5, 96];
  let seed = 7;
  const noise = () => (seed = (seed * 48271) % 2147483647) / 2147483647 < 0.5;
  return (
    <AbsoluteFill style={{ background: color.violet, color: color.ink }}>
      {issuers.map((issuer, i) => (
        <div key={issuer} style={{ ...place(MARGIN, MARGIN + i * row, { width: ACROSS, height: row }), display: "flex", alignItems: "center", justifyContent: "space-between" }}>
          <div style={heavy(112)}>{issuer}</div>
          {i < open ? <Blocks text={halves(issuer)} height={high} /> : (
            <svg viewBox={`0 0 104 ${ROWS * TALL}`} height={high} shapeRendering="crispEdges"><path d={toPath(104, ROWS, noise, TALL)} fill="currentColor" /></svg>
          )}
        </div>
      ))}
    </AbsoluteFill>
  );
};

/** The bytes of one account, field by field. */
const Bytes = () => {
  const [{ secret, name, issuer }] = ACCOUNTS;
  const fields: [string, number[], string][] = [
    ["secret", base32(secret), secret], ["name", utf8(name), name], ["issuer", utf8(issuer), issuer],
    ["algorithm", [1], "SHA-1"], ["digits", [1], "6"], ["type", [2], "TOTP"],
  ];
  const row = DOWN / fields.length;
  return (
    <AbsoluteFill style={{ background: color.ink, color: color.violet }}>
      {fields.map(([label, bytes, meaning], i) => (
        <div key={label} style={{ ...place(MARGIN, MARGIN + i * row, { width: ACROSS, height: row }), display: "flex", alignItems: "center", gap: 8 }}>
          <div style={{ ...heavy(56), width: 292, color: color.paper }}>{label}</div>
          {bytes.map((byte, j) => (
            <div key={j} style={{ width: 62, height: 84, display: "grid", placeItems: "center", background: color.violet, color: color.ink, font: `700 36px ${font.mono}` }}>{byte.toString(16).padStart(2, "0").toUpperCase()}</div>
          ))}
          <div style={{ font: `700 44px ${font.mono}`, marginLeft: 24 }}>{meaning}</div>
        </div>
      ))}
    </AbsoluteFill>
  );
};

/** Five commands, one code. */
const Commands = () => (
  <AbsoluteFill style={{ background: color.violet, color: color.ink }}>
    <div style={{ ...place(MARGIN, MARGIN), font: `700 84px/${DOWN / 5}px ${font.mono}`, letterSpacing: "-0.03em", whiteSpace: "pre" }}>
      {["oathtool", "pass otp", "cotp", "totp-cli", "tofa"].map((command) => <div key={command}>❯ {command}</div>)}
    </div>
    <svg viewBox={`0 0 23 ${2 * ROWS * TALL + 1.4}`} style={place(MARGIN + ACROSS - 760, MARGIN, { width: 760, height: DOWN })} preserveAspectRatio="none" shapeRendering="crispEdges">
      <path d={blocks("856")} fill="currentColor" />
      <path d={blocks("429")} fill="currentColor" transform={`translate(0 ${ROWS * TALL + 1.4})`} />
    </svg>
  </AbsoluteFill>
);

/** The QR code of a site, which the computer reads on its own screen. */
const OnScreen = () => {
  const [size, line] = [498, 400];
  const card = cardSize(size);
  const x = PICTURE.width - MARGIN - card.width;
  return (
    <AbsoluteFill style={{ background: color.paper, color: color.ink }}>
      <div style={{ ...place(0, 0, { width: PICTURE.width, height: line }), background: color.violet, opacity: 0.35 }} />
      <div style={place(x + size * EDGE, MARGIN + size * EDGE)}><Qr issuer="GitHub" size={size} /></div>
      <div style={{ ...place(x, MARGIN), clipPath: `inset(0 0 ${card.height + MARGIN - line}px 0)` }}><Card issuer="GitHub" size={size} /></div>
      <div style={{ ...place(0, line - 14, { width: PICTURE.width, height: 14 }), background: color.violet }} />
      <TerminalWindow title="zsh" padding="28px 34px" style={place(MARGIN, MARGIN, { width: x - 2 * MARGIN, height: DOWN })}>
        <Terminal take={scan as unknown as Take} second={3.1} fontSize={54} lineHeight={1.5} rows={5} cols={24} cursor />
      </TerminalWindow>
    </AbsoluteFill>
  );
};

/** How the keys come out of each app. A filled block means that they do, as in the comparison of the site. */
const Exits = () => {
  const apps: [app: string, gives: string, none?: true][] = [
    ["Google Authenticator", "QR codes"], ["2FAS", "A file"], ["Aegis", "A file or links"], ["Ente Auth", "A file or links"],
    ["Proton Authenticator", "A file"], ["Bitwarden", "A file"], ["1Password", "A file"], ["KeePassXC", "A file"],
    ["Microsoft Authenticator", "Nothing", true], ["Authy", "Ask in writing", true], ["FreeOTP", "A file"], ["TOFA", "Links or QR codes"],
  ];
  return (
    <AbsoluteFill style={{ background: color.violet, padding: MARGIN, display: "grid", gridTemplateColumns: "repeat(4, 1fr)", gridTemplateRows: "repeat(3, 1fr)", gap: 12 }}>
      {apps.map(([app, gives, none]) => (
        <div key={app} style={{ display: "flex", flexDirection: "column", justifyContent: "space-between", padding: "20px 24px 18px", background: none ? "rgba(10,10,18,.14)" : color.ink, color: none ? color.ink : color.violet }}>
          <div style={{ ...heavy(51), whiteSpace: "normal" }}>{app}</div>
          <div style={{ font: `500 34px/1.2 ${font.sans}`, color: none ? color.ink : color.paper }}>{gives}</div>
        </div>
      ))}
    </AbsoluteFill>
  );
};

/** A code that goes straight to the command that asks for it. */
const Token = () => {
  const code = digits(codeOf("AWS"));
  return (
    <AbsoluteFill style={{ background: color.ink, color: color.violet }}>
      <pre style={{ ...place(MARGIN, MARGIN - 14), margin: 0, color: color.paper, font: `700 65px/1.32 ${font.mono}` }}>
        {"aws sts get-session-token \\\n  --serial-number $MFA_DEVICE \\\n  --token-code "}
        <span style={{ color: color.violet }}>$(tofa code aws --raw)</span>
      </pre>
      {[0, 3].map((from) => (
        <svg key={from} viewBox={`0 0 ${HALF} ${ROWS * TALL}`} preserveAspectRatio="none" shapeRendering="crispEdges" style={place(MARGIN + (from ? ACROSS / 2 + 30 : 0), 400, { width: ACROSS / 2 - 30, height: DOWN + MARGIN - 400 })}>
          <path d={code.slice(from, from + 3).join("")} fill="currentColor" />
        </svg>
      ))}
    </AbsoluteFill>
  );
};

/** When each app for the Mac was last updated. */
const Updates = () => {
  const apps: [string, number, number][] = [
    ["Step Two", 2022, 12], ["OTP Auth", 2023, 10], ["OTP Conductor", 2024, 7], ["G2FA", 2026, 3], ["KeePassXC", 2026, 10], ["Ente Auth", 2026, 11],
    ["Apple Passwords", 2026, 12], ["Proton Authenticator", 2026, 12], ["1Password", 2026, 12], ["Authenticator App", 2026, 12], ["TOFA", 2026, 12],
  ];
  const [month, row] = [ACROSS / 60, (DOWN - 70) / apps.length];
  return (
    <AbsoluteFill style={{ background: color.violet, color: color.ink }}>
      {[2022, 2023, 2024, 2025, 2026].map((year, i) => (
        <React.Fragment key={year}>
          {i % 2 === 1 && <div style={{ ...place(MARGIN + i * 12 * month, 0, { width: 12 * month, height: PICTURE.height }), background: "rgba(10,10,18,.08)" }} />}
          <div style={{ ...place(MARGIN + i * 12 * month + 14, DOWN + MARGIN - 44), ...heavy(46) }}>{year}</div>
        </React.Fragment>
      ))}
      <div style={{ ...place(MARGIN + 8, 432), ...heavy(132) }}>Last<br />updated</div>
      {apps.map(([app, year, last], i) => {
        const x = MARGIN + ((year - 2022) * 12 + last) * month;
        const late = year < 2026;
        return (
          <React.Fragment key={app}>
            <div style={{ ...place(x - month, MARGIN + i * row, { width: month, height: row - 6 }), background: color.ink }} />
            <div style={{ ...place(late ? x + 14 : 0, MARGIN + i * row, late ? {} : { width: x - month - 14 }), ...heavy(46), lineHeight: `${row - 8}px`, textAlign: late ? "left" : "right" }}>{app}</div>
          </React.Fragment>
        );
      })}
    </AbsoluteFill>
  );
};

const PICTURES: Record<(typeof GUIDES)[number], React.FC> = {
  "google-authenticator-mac": SameCode,
  "export-google-authenticator": Transfer,
  "export-authy": Decrypted,
  "otpauth-migration": Bytes,
  "totp-cli": Commands,
  "authy-desktop-alternative": OnScreen,
  "export-2fa-codes": Exits,
  "aws-cli-mfa": Token,
  "mac-authenticator-apps": Updates,
};

/** One picture for each guide of the site, a frame each. */
export const GuidePictures: React.FC = () => {
  const Picture = PICTURES[GUIDES[useCurrentFrame()]];
  return <Picture />;
};
