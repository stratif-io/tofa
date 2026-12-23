/** What the film is called, on its page and in the results of a search. */
export const FILM = {
  title: 'How TOFA works, in half a minute',
  description: 'Scan a 2FA QR code once, keep it in an encrypted vault on your computer, and take the code from your shell, a full-screen terminal or your Mac’s menu bar.',
} as const;

/** Its shots, told in words. `at` is the second where each one can be joined: see script.ts, in demo-video. */
export const MOMENTS = [
  { at: 0, title: 'Turn on 2FA', text: 'A site shows a QR code, and asks for your phone. Your computer can read it too.' },
  { at: 4, title: 'Scan it once', text: '`tofa scan` looks at your screen, finds the code and adds the account.' },
  { at: 9, title: 'Keep it forever', text: 'Your accounts live in one encrypted vault, on your computer, behind your passphrase.' },
  { at: 15, title: 'Six digits, please', text: 'Another day, the site asks for a code. You can take it from three places.' },
  { at: 17, title: 'In your shell', text: '`tofa code github --copy`, and the code is ready to paste.' },
  { at: 21, title: 'In a full-screen terminal', text: '`tofa` on its own shows all your accounts.' },
  { at: 23, title: 'In your Mac’s menu bar', text: 'Click Sir Wink, type a few letters, click the code.' },
  { at: 27, title: 'Signed in', text: 'Paste it, and you are in. Your phone is still in your pocket.' },
] as const;
