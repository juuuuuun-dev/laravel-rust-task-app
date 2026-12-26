import type { Page } from '@playwright/test';

import { enableTwoFactor, expect, logIn, logOut, register, test } from './support';

async function submitCode(page: Page, code: string) {
    await page.getByLabel('Authentication code').fill(code);
    await page.getByRole('button', { name: 'Continue' }).click();
}

async function submitRecoveryCode(page: Page, code: string) {
    await page.getByRole('button', { name: 'Use a recovery code' }).click();
    await page.getByLabel('Recovery code').fill(code);
    await page.getByRole('button', { name: 'Continue' }).click();
}

test('logging in asks for an authentication code once two-factor is on', async ({ page }) => {
    const account = await register(page);
    const { nextCode } = await enableTwoFactor(page);
    await logOut(page);

    await logIn(page, account);
    await expect(page).toHaveURL('/two-factor-challenge');
    await submitCode(page, nextCode);

    await expect(page).toHaveURL('/tasks');
});

test('a recovery code logs in only once', async ({ page }) => {
    const account = await register(page);
    const { recoveryCodes } = await enableTwoFactor(page);
    await logOut(page);

    await logIn(page, account);
    await submitRecoveryCode(page, recoveryCodes[0]);
    await expect(page).toHaveURL('/tasks');

    await logOut(page);
    await logIn(page, account);
    await submitRecoveryCode(page, recoveryCodes[0]);

    await expect(page.getByText('The provided two factor authentication code was invalid.')).toBeVisible();
    await expect(page).toHaveURL('/two-factor-challenge');
});

test('a trusted device skips the code until it is removed', async ({ page }) => {
    const account = await register(page);
    const { nextCode } = await enableTwoFactor(page);
    await logOut(page);

    await logIn(page, account);
    await page.getByLabel('Trust this device for 30 days').check();
    await submitCode(page, nextCode);
    await expect(page).toHaveURL('/tasks');

    await logOut(page);
    await logIn(page, account);
    await expect(page).toHaveURL('/tasks');

    await page.goto('/settings/two-factor');
    await expect(page.getByText('(This device)')).toBeVisible();
    await page.getByRole('button', { name: 'Remove' }).click();
    await expect(page.getByText('No trusted devices.')).toBeVisible();

    await logOut(page);
    await logIn(page, account);
    await expect(page).toHaveURL('/two-factor-challenge');
});

test('turning two-factor off lets the password alone log in', async ({ page }) => {
    const account = await register(page);
    await enableTwoFactor(page);

    const disableForm = page.locator('form').filter({ has: page.getByRole('button', { name: 'Disable' }) });
    await disableForm.getByLabel('Current password').fill(account.password);
    await disableForm.getByRole('button', { name: 'Disable' }).click();
    await expect(page.getByText('Two-factor authentication is off.')).toBeVisible();

    await logOut(page);
    await logIn(page, account);

    await expect(page).toHaveURL('/tasks');
});
