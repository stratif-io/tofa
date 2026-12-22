// === Issuer brand icons ===
//
// Maps a normalised issuer name (lowercase, alphanumerics only) to the
// corresponding sprite symbol id and a tint colour.
//
// Sources:
//  - SVG paths: simpleicons.org (CC0), bundled into assets/svg/sprite.svg
//  - Colours: simpleicons brand hex, or null for black logos, which take the
//    colour of the text.
//
// To add an icon:
//  1. Drop the upstream 24x24 SVG path into sprite.svg as
//     <symbol id="issuer-<slug>" viewBox="0 0 24 24"><path d="…"/></symbol>
//  2. Add an entry to ICONS below keyed by the lowercase alphanumeric slug.
//  3. (Optional) Add an alias in ALIASES if users may type the issuer
//     differently.

const ICONS = {
  github:           { id: 'issuer-github',          color: null },
  google:           { id: 'issuer-google',          color: '#4285F4' },
  microsoft:        { id: 'issuer-microsoft',       color: '#00A4EF' },
  amazonaws:        { id: 'issuer-amazonaws',       color: '#FF9900' }, // the orange of the smile
  apple:            { id: 'issuer-apple',           color: null },
  x:                { id: 'issuer-x',               color: null },
  facebook:         { id: 'issuer-facebook',        color: '#0866FF' },
  discord:          { id: 'issuer-discord',         color: '#5865F2' },
  slack:            { id: 'issuer-slack',           color: '#4A154B' },
  dropbox:          { id: 'issuer-dropbox',         color: '#0061FF' },
  cloudflare:       { id: 'issuer-cloudflare',      color: '#F38020' },
  linkedin:         { id: 'issuer-linkedin',        color: '#0A66C2' },
  gitlab:           { id: 'issuer-gitlab',          color: '#FC6D26' },
  bitbucket:        { id: 'issuer-bitbucket',       color: '#0052CC' },
  vercel:           { id: 'issuer-vercel',          color: null },
  notion:           { id: 'issuer-notion',          color: null },
  paypal:           { id: 'issuer-paypal',          color: '#003087' },
  coinbase:         { id: 'issuer-coinbase',        color: '#0052FF' },
  npm:              { id: 'issuer-npm',             color: '#CB3837' },
  docker:           { id: 'issuer-docker',          color: '#2496ED' },
  reddit:           { id: 'issuer-reddit',          color: '#FF4500' },
  twitch:           { id: 'issuer-twitch',          color: '#9146FF' },
  shopify:          { id: 'issuer-shopify',         color: '#7AB55C' },
  stripe:           { id: 'issuer-stripe',          color: '#635BFF' },
  atlassian:        { id: 'issuer-atlassian',       color: '#0052CC' },
  heroku:           { id: 'issuer-heroku',          color: '#79589F' },
  digitalocean:     { id: 'issuer-digitalocean',    color: '#0080FF' },
  wordpress:        { id: 'issuer-wordpress',       color: '#21759B' },
  bitwarden:        { id: 'issuer-bitwarden',       color: '#175DDC' },
  protonmail:       { id: 'issuer-protonmail',      color: '#6D4AFF' },
  mailchimp:        { id: 'issuer-mailchimp',       color: '#FFE01B' },
  adobe:            { id: 'issuer-adobe',           color: '#FF0000' },
  authelia:         { id: 'issuer-authelia',        color: '#FD4B2D' },
  ovh:              { id: 'issuer-ovh',             color: '#123F6D' },
};

// Common alternative names users may enter. Mapped to the canonical slug
// in ICONS. Match is case-insensitive and ignores non-alphanumerics.
const ALIASES = {
  aws:                  'amazonaws',
  amazon:               'amazonaws',
  amazonwebservices:    'amazonaws',
  twitter:              'x',
  meta:                 'facebook',
  microsoft365:         'microsoft',
  office365:            'microsoft',
  azure:                'microsoft',
  proton:               'protonmail',
  protonvpn:            'protonmail',
  gcp:                  'google',
  googlecloud:          'google',
  gmail:                'google',
  googleworkspace:      'google',
};

function normaliseSlug(s) {
  return String(s || '').toLowerCase().replace(/[^a-z0-9]+/g, '');
}

/** The logo of this issuer, if we have it: its id in the sprite and its colour. */
export function iconForIssuer(issuer) {
  const slug = normaliseSlug(issuer);
  const icon = ICONS[ALIASES[slug] || slug];
  return icon ? { id: icon.id, color: readable(icon.color) } : null;
}

// Slack's purple disappears on black and Mailchimp's yellow on white. A third of
// the text's colour is enough to tell every logo from the background.
function readable(color) {
  return color ? `color-mix(in srgb, ${color} 65%, var(--text))` : 'var(--text)';
}
