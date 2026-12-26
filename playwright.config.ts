import { defineConfig, devices } from '@playwright/test';

const baseURL = 'http://127.0.0.1:8100';
const ci = Boolean(process.env.CI);

export default defineConfig({
    testDir: 'e2e',
    outputDir: 'target/e2e/results',
    reporter: [['list'], ['html', { outputFolder: 'target/e2e/report', open: 'never' }]],
    // One SQLite file and one set of in-memory rate limits are shared by every test.
    // Registration allows 10 per minute per IP: past that many registering tests, share accounts between them.
    workers: 1,
    forbidOnly: ci,
    retries: ci ? 1 : 0,
    use: {
        baseURL,
        trace: 'on-first-retry',
        screenshot: 'only-on-failure',
    },
    projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'] } }],
    webServer: {
        command: 'node e2e/server.ts',
        url: `${baseURL}/up`,
        reuseExistingServer: false,
    },
});
