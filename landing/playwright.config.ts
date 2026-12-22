import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: './tests/e2e',
  webServer: {
    command: 'npm run preview -- --port 4321',
    url: 'http://localhost:4321',
    reuseExistingServer: true, // CI starts the image that goes online.
    timeout: 30_000,
  },
  use: { baseURL: 'http://localhost:4321' },
});
