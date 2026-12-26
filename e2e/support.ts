import { randomUUID } from 'node:crypto';

import { expect, type Page, test as base } from '@playwright/test';
import { Secret, TOTP } from 'otpauth';

export { expect };

export const test = base.extend({
    page: async ({ page }, provide) => {
        // The web fonts are the only third-party request the pages make.
        await page.route('https://fonts.bunny.net/**', (route) => route.abort());
        await provide(page);
    },
});

export type Account = { name: string; email: string; password: string };

const STEP_MS = 30_000;

export async function register(page: Page): Promise<Account> {
    const account = { name: 'E2E User', email: `${randomUUID()}@example.com`, password: 'correct-horse-battery' };

    await page.goto('/register');
    await page.getByLabel('Name').fill(account.name);
    await page.getByLabel('Email').fill(account.email);
    await page.getByLabel('Password', { exact: true }).fill(account.password);
    await page.getByLabel('Confirm password').fill(account.password);
    await page.getByRole('button', { name: 'Register' }).click();
    await expect(page).toHaveURL('/tasks');

    return account;
}

/** Submits the login form; where it leads depends on the account, so callers assert that. */
export async function logIn(page: Page, { email, password }: Pick<Account, 'email' | 'password'>) {
    await page.goto('/login');
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password').fill(password);
    await page.getByRole('button', { name: 'Log in' }).click();
}

export async function logOut(page: Page) {
    await page.goto('/tasks');
    await page.getByRole('button', { name: 'Log out' }).click();
    await expect(page).toHaveURL('/');
}

export async function enableTwoFactor(page: Page) {
    await page.goto('/settings/two-factor');
    await page.getByRole('button', { name: 'Enable' }).click();

    const secret = await page.getByText("Can't scan?").locator('span').innerText();
    const totp = new TOTP({ secret: Secret.fromBase32(secret) });
    const step = Math.floor(Date.now() / STEP_MS);

    await page.getByLabel('Authentication code').fill(totp.generate({ timestamp: step * STEP_MS }));
    await page.getByRole('button', { name: 'Confirm' }).click();
    await expect(page.getByText('Two-factor authentication is on.')).toBeVisible();

    const recoveryCodes = await page
        .locator('section')
        .filter({ has: page.getByRole('heading', { name: 'Recovery codes' }) })
        .getByRole('listitem')
        .allInnerTexts();

    // A code is accepted only once. The server also takes the next step's code, so there is no need to wait for it.
    const nextCode = totp.generate({ timestamp: (step + 1) * STEP_MS });

    return { recoveryCodes, nextCode };
}
