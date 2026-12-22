import type { CollectionEntry } from 'astro:content';
import faq from '../content/faq.json';
import { SITE } from './seo';

const author = { '@type': 'Person', name: 'Carlo Abi Chahine' } as const;
const publisher = { '@type': 'Organization', name: 'Stratif', url: 'https://stratif.io', logo: 'https://tofa.stratif.io/favicon.svg' } as const;

export const softwareApplicationSchema = {
  '@context': 'https://schema.org',
  '@type': 'SoftwareApplication',
  name: 'TOFA',
  operatingSystem: 'macOS, Linux',
  applicationCategory: 'SecurityApplication',
  description: 'Open-source TOTP authenticator for your terminal and your Mac’s menu bar. Your 2FA codes stay in one encrypted file on your machine. Imports from Google Authenticator, Aegis, 2FAS, Bitwarden and more.',
  offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
  downloadUrl: 'https://github.com/stratif-io/tofa/releases',
  license: 'https://opensource.org/licenses/MIT',
  author,
  publisher,
} as const;

export const videoSchema = {
  '@context': 'https://schema.org',
  '@type': 'VideoObject',
  name: 'TOFA: the life of one 2FA code',
  description: 'One account, open in a shell, in the full-screen terminal and in the Mac app, while its code runs out.',
  thumbnailUrl: 'https://tofa.stratif.io/film/poster.webp',
  contentUrl: 'https://tofa.stratif.io/film/tofa.mp4',
  uploadDate: '2026-12-22T00:00:00+02:00',
  duration: 'PT40S',
} as const;

export const faqPageSchema = {
  '@context': 'https://schema.org',
  '@type': 'FAQPage',
  mainEntity: faq.entries.map((e) => ({
    '@type': 'Question',
    name: e.q,
    acceptedAnswer: { '@type': 'Answer', text: e.a },
  })),
} as const;

/** The name that search engines show for the site, and the one that tells it from its namesakes. */
export const webSiteSchema = {
  '@context': 'https://schema.org',
  '@type': 'WebSite',
  name: SITE.name,
  alternateName: ['TOFA 2FA', 'TOFA authenticator'],
  url: `${SITE.url}/`,
} as const;

export const organizationSchema = {
  '@context': 'https://schema.org',
  '@type': 'Organization',
  name: 'Stratif',
  url: 'https://stratif.io',
  logo: 'https://tofa.stratif.io/favicon.svg',
} as const;

export const guideSchemas = ({ id, data }: CollectionEntry<'guides'>) => {
  const url = `${SITE.url}/guides/${id}`;
  const path = [{ name: SITE.name, item: SITE.url }, { name: 'Guides', item: `${SITE.url}/guides` }, { name: data.heading, item: url }];
  return [
    {
      '@context': 'https://schema.org',
      '@type': 'TechArticle',
      headline: data.heading,
      description: data.description,
      url,
      image: SITE.ogImage,
      dateModified: data.checked.toISOString(),
      author,
      publisher,
    },
    {
      '@context': 'https://schema.org',
      '@type': 'BreadcrumbList',
      itemListElement: path.map((place, i) => ({ '@type': 'ListItem', position: i + 1, ...place })),
    },
  ];
};
