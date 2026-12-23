import React from "react";
import { color } from "./timeline";

const LID = { width: 900, height: 550 };
const BASE = { width: 1090, height: 42 };
/** Where it stands when its lid is open, from the middle of the hinge. */
export const LID_TOP = -LID.height;

/** The computer that holds the vault. `shut` goes from 0 (open) to 1: the lid comes towards us. */
export const Laptop: React.FC<{ x: number; y: number; shut?: number; children: React.ReactNode }> = ({ x, y, shut = 0, children }) => (
  <div style={{ position: "absolute", left: x, top: y }}>
    <div
      style={{
        position: "absolute",
        left: -LID.width / 2,
        bottom: 0,
        ...LID,
        boxSizing: "border-box",
        padding: 24,
        borderRadius: "34px 34px 0 0",
        background: color.ink,
        transform: `perspective(6000px) rotateX(${shut * -88}deg)`,
        transformOrigin: "50% 100%",
      }}
    >
      <div style={{ height: "100%", display: "grid", placeItems: "center", borderRadius: 12, background: color.surface, color: color.violet }}>{shut < 0.9 && children}</div>
    </div>
    <div style={{ position: "absolute", left: -BASE.width / 2, top: 0, ...BASE, borderRadius: "6px 6px 30px 30px", background: color.ink }}>
      <div style={{ width: 190, height: 14, margin: "0 auto", borderRadius: "0 0 12px 12px", background: color.surface }} />
    </div>
  </div>
);
