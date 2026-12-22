export interface SeoProps {
  title?: string;
  description?: string;
  index?: boolean;
  type?: 'website' | 'article';
}

export const SITE = {
  url: 'https://tofa.stratif.io',
  name: 'TOFA',
  defaultTitle: 'TOFA: your 2FA codes in the terminal and the menu bar',
  defaultDescription: 'Open-source TOTP authenticator for your terminal and your Mac’s menu bar. Your 2FA codes in one encrypted file: no phone, no account, no cloud.',
  ogImage: 'https://tofa.stratif.io/og.png',
  repo: 'https://github.com/stratif-io/tofa',
} as const;

export const resolveSeo = ({ title = SITE.defaultTitle, description = SITE.defaultDescription, index = true, type = 'website' }: SeoProps) =>
  ({ title, description, index, type });
