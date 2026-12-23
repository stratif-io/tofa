import React from "react";
import { AbsoluteFill } from "remotion";
import { App, MenuBar } from "./MenuBar";
import { Terminal, TerminalWindow, type Take } from "./Terminal";
import tui from "./takes/tui.json";
import watch from "./takes/watch.json";
import { color, HEIGHT, MARGIN, WIDTH } from "./timeline";

/** A second of the recordings: a new code has just come, in all three at once. */
const SECOND = 30.7;
const LEFT = 1090;

/** The picture that opens the documentation. It is not in the film. */
export const ThreeFaces: React.FC = () => (
  <AbsoluteFill style={{ background: color.violet }}>
    <TerminalWindow title="zsh" bar={42} padding="16px 24px" style={{ position: "absolute", left: MARGIN, top: 56, width: LEFT }}>
      <Terminal take={watch as unknown as Take} second={SECOND} fontSize={31} rows={4} />
    </TerminalWindow>
    <TerminalWindow title="tofa" bar={42} padding="4px 12px 10px" style={{ position: "absolute", left: MARGIN, top: 318, width: LEFT, height: HEIGHT - 318 - 56 }}>
      <Terminal take={tui as unknown as Take} second={SECOND} fontSize={24.6} />
    </TerminalWindow>
    <div style={{ position: "absolute", right: MARGIN, top: 56, width: WIDTH - 3 * MARGIN - LEFT + 24 }}>
      <MenuBar scale={2.1} pressed time="10:54 PM" closed={1} style={{ borderRadius: 10 }} />
      <App picture="list-30" left={60 - SECOND} scale={1.86} style={{ margin: "14px auto 0" }} />
    </div>
  </AbsoluteFill>
);
