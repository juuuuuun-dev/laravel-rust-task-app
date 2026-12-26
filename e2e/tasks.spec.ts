import { expect, register, test } from './support';

test('a task can be added, completed and deleted', async ({ page }) => {
    await register(page);
    const task = page.getByRole('listitem').filter({ hasText: 'Buy milk' });
    // The title button, as opposed to "Delete Buy milk".
    const toggle = task.getByRole('button', { name: /^Buy milk/ });

    await page.getByLabel('Task title').fill('Buy milk');
    await page.getByLabel('Task description').fill('Two cartons');
    await page.getByRole('button', { name: 'Add' }).click();

    await expect(task).toContainText('Two cartons');
    await expect(page.getByLabel('Task title')).toHaveValue('');
    await page.reload();
    await expect(toggle).toHaveAttribute('aria-pressed', 'false');

    await toggle.click();

    await expect(toggle).toHaveAttribute('aria-pressed', 'true');
    await page.reload();
    await expect(toggle).toHaveAttribute('aria-pressed', 'true');

    await task.getByRole('button', { name: 'Delete Buy milk' }).click();

    await expect(task).toHaveCount(0);
    await page.reload();
    await expect(page.getByRole('heading', { name: 'Tasks' })).toBeVisible();
    await expect(task).toHaveCount(0);
});
