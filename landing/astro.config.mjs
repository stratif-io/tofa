import { readFileSync } from 'node:fs';
import { defineConfig } from 'astro/config';
import react from '@astrojs/react';
import sitemap from '@astrojs/sitemap';
import { satteri } from '@astrojs/markdown-satteri';
import tailwindcss from '@tailwindcss/vite';
import { cellTitles } from './src/lib/cells.mjs';

/** Search engines trust the dates of a site map only while they are true: a guide has one, `checked`. */
const dated = (page) => {
  const guide = page.url.split('/guides/')[1];
  if (!guide) return page;
  const text = readFileSync(new URL(`./src/content/guides/${guide}.md`, import.meta.url), 'utf8');
  return { ...page, lastmod: text.match(/^checked: (.+)$/m)[1] };
};

export default defineConfig({
  site: 'https://tofa.stratif.io',
  integrations: [
    react(),
    sitemap({ serialize: dated }),
  ],
  vite: {
    plugins: [tailwindcss()],
    // A small font would become a `data:` address, which the security policy of nginx.conf refuses.
    build: { assetsInlineLimit: (path) => (path.endsWith('.woff2') ? false : undefined) },
  },
  build: { format: 'directory' },
  trailingSlash: 'never', // One address for each page, the one that nginx.conf serves.
  markdown: {
    syntaxHighlight: false, // Two colours are enough.
    processor: satteri({ hastPlugins: [cellTitles] }),
  },
  compressHTML: true, // The default drops the space between two tags on separate lines.
});
