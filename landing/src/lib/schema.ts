import type { CollectionEntry } from 'astro:content';
import faq from '../content/faq.json';
import { FILM, MOMENTS } from './film';
import { inline } from './inline';
import { SITE } from './seo';

const HOME = `${SITE.url}/`;
const author = { '@type': 'Person', name: 'Carlo Abi Chahine', url: 'https://github.com/cabichahine' } as const;
const publisher = { '@type': 'Organization', name: 'Stratif', url: 'https://stratif.io' } as const;

/** The name that search engines show for the site, and those that tell it from its namesakes. */
export const webSiteSchema = {
  '@context': 'https://schema.org',
  '@type': 'WebSite',
  name: SITE.name,
  alternateName: ['TOFA 2FA', 'TOFA authenticator', 'tofa.stratif.io'],
  url: HOME,
} as const;

export const softwareApplicationSchema = {
  '@context': 'https://schema.org',
  '@type': 'SoftwareApplication',
  name: 'TOFA',
  url: HOME,
  mainEntityOfPage: HOME,
  image: `${SITE.url}/tofa-terminal-and-menu-bar.webp`,
  sameAs: [SITE.repo, 'https://crates.io/crates/tofa'],
  operatingSystem: 'macOS, Linux',
  applicationCategory: 'SecurityApplication',
  description: 'Open-source TOTP authenticator for your terminal and your Mac’s menu bar. Your 2FA codes stay in one encrypted file on your machine. Imports from Google Authenticator, Aegis, 2FAS, Bitwarden and more.',
  offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
  downloadUrl: 'https://github.com/stratif-io/tofa/releases',
  license: 'https://opensource.org/licenses/MIT',
  author,
  publisher,
} as const;

const LENGTH = 34;

/** On the page of the film, and nowhere else: a video result leads to the page where it is the subject. */
export const videoSchema = {
  '@context': 'https://schema.org',
  '@type': 'VideoObject',
  name: FILM.title,
  description: FILM.description,
  thumbnailUrl: `${SITE.url}/film/poster.webp`,
  contentUrl: `${SITE.url}/film/tofa.mp4`,
  uploadDate: '2026-12-23T00:00:00+02:00',
  duration: `PT${LENGTH}S`,
  creator: author,
  hasPart: MOMENTS.map(({ at, title }, i) => ({
    '@type': 'Clip',
    name: title,
    startOffset: at,
    endOffset: MOMENTS[i + 1]?.at ?? LENGTH,
    url: `${SITE.url}/film?t=${at}`,
  })),
} as const;

export const faqPageSchema = {
  '@context': 'https://schema.org',
  '@type': 'FAQPage',
  mainEntity: faq.entries.map((e) => ({
    '@type': 'Question',
    name: e.q,
    acceptedAnswer: { '@type': 'Answer', text: inline(e.a) },
  })),
} as const;

export const guideSchemas = ({ id, data }: CollectionEntry<'guides'>) => {
  const url = `${SITE.url}/guides/${id}`;
  const path = [{ name: SITE.name, item: HOME }, { name: 'Guides', item: `${SITE.url}/guides` }, { name: data.heading, item: url }];
  return [
    {
      '@context': 'https://schema.org',
      '@type': 'Article', // Google reads no more precise type, such as TechArticle.
      headline: data.heading,
      description: data.description,
      mainEntityOfPage: url,
      image: `${url}.png`,
      datePublished: data.published.toISOString(),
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
