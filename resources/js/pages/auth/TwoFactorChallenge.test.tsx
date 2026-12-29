import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vite-plus/test';
import TwoFactorChallenge from './TwoFactorChallenge';

vi.mock('@inertiajs/react', async (importOriginal) => ({
    ...(await importOriginal()),
    Head: () => null,
}));

describe('auth/TwoFactorChallenge', () => {
    it('asks for an authentication code and can switch to a recovery code', async () => {
        render(<TwoFactorChallenge />);

        expect(screen.getByRole('heading', { name: 'Two-factor authentication' })).toBeInTheDocument();
        expect(screen.getByLabelText('Authentication code')).toHaveAttribute('name', 'code');

        await userEvent.click(screen.getByRole('button', { name: 'Use a recovery code' }));

        expect(screen.getByLabelText('Recovery code')).toHaveAttribute('name', 'recovery_code');
    });

    it('offers to trust the device', () => {
        render(<TwoFactorChallenge />);

        expect(screen.getByLabelText('Trust this device for 30 days')).toHaveAttribute('name', 'remember_device');
    });
});
