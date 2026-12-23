import type { Page } from '@playwright/test';

/** What a page says of itself to search engines. */
export const described = (page: Page) =>
  page.locator('script[type="application/ld+json"]').evaluateAll((all) => all.map((one) => JSON.parse(one.textContent!)));
