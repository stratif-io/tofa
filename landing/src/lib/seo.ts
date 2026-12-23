/** A picture of the site, which a shared link shows: about twice as wide as high. */
export interface Picture { src: string; width: number; height: number; alt: string }

export interface SeoProps {
  title?: string;
  description?: string;
  index?: boolean;
  type?: 'website' | 'article' | 'video.other';
  image?: Picture;
}

export const SITE = {
  url: 'https://tofa.stratif.io',
  name: 'TOFA',
  defaultTitle: 'TOFA: 2FA authenticator for your terminal and Mac menu bar',
  defaultDescription: 'Open-source TOTP authenticator for your terminal and your Mac’s menu bar. Your 2FA codes in one encrypted file: no phone, no account, no cloud.',
  repo: 'https://github.com/stratif-io/tofa',
} as const;

const card: Picture = { src: '/og.png', width: 1200, height: 630, alt: 'Leave your phone in your pocket. TOFA, 2FA codes in your terminal and menu bar.' };

export const resolveSeo = ({ title = SITE.defaultTitle, description = SITE.defaultDescription, index = true, type = 'website', image = card }: SeoProps) =>
  ({ title, description, index, type, image });
