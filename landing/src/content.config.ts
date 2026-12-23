import { defineCollection } from 'astro:content';
import { glob } from 'astro/loaders';
import { z } from 'astro/zod';

/** What people look for, answered with TOFA: one page each, at /guides/<name of the file>. */
const guides = defineCollection({
  loader: glob({ pattern: '*.md', base: './src/content/guides' }),
  schema: z.object({
    title: z.string().max(60), // In the results of a search, where more is cut.
    description: z.string().max(160),
    heading: z.string(), // On the page, and in the list of the guides.
    answer: z.string(), // The whole answer, in two or three sentences: many readers need nothing else.
    picture: z.string(), // What public/guides/<name of the file>.png shows, for who cannot see it.
    order: z.number(), // In the list, the most asked first.
    published: z.coerce.date(),
    checked: z.coerce.date(), // When every command and every fact was last checked.
  }),
});

export const collections = { guides };
