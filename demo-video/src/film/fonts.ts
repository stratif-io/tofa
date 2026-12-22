import { loadFont as loadSchibsted } from "@remotion/google-fonts/SchibstedGrotesk";
import { loadFont as loadJetBrainsMono } from "@remotion/google-fonts/JetBrainsMono";

const sans = loadSchibsted("normal", { weights: ["500", "700", "900"], subsets: ["latin"] });
const mono = loadJetBrainsMono("normal", { weights: ["400", "700"], subsets: ["latin"] });

export const font = {
  sans: `${sans.fontFamily}, Arial, sans-serif`,
  mono: `${mono.fontFamily}, Menlo, monospace`,
};
