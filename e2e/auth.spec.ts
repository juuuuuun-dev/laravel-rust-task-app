import { expect, logIn, logOut, register, test } from './support';

test('a new user can register, log out and log back in', async ({ page }) => {
    const account = await register(page);
    await expect(page.getByText(account.name)).toBeVisible();

    await logOut(page);
    await logIn(page, account);

    await expect(page).toHaveURL('/tasks');
    await expect(page.getByText(account.name)).toBeVisible();
});

test('a guest is sent to the login page', async ({ page }) => {
    await page.goto('/tasks');

    await expect(page).toHaveURL('/login');
});

test('wrong credentials keep the user on the login page', async ({ page }) => {
    await logIn(page, { email: 'nobody@example.com', password: 'not-the-password' });

    await expect(page.getByText('These credentials do not match our records.')).toBeVisible();
    await expect(page).toHaveURL('/login');
});
