import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vite-plus/test';
import TwoFactor from './TwoFactor';

vi.mock('@inertiajs/react', async (importOriginal) => ({
    ...(await importOriginal()),
    Head: () => null,
}));

describe('settings/TwoFactor', () => {
    it('offers to enable two-factor authentication when it is off', () => {
        render(<TwoFactor enabled={false} secret={null} qr_code={null} recovery_codes={null} trusted_devices={[]} />);

        expect(screen.getByRole('button', { name: 'Enable' })).toBeInTheDocument();
    });

    it('shows the QR code and a confirmation form while setup is pending', () => {
        render(<TwoFactor enabled={false} secret="ABC123" qr_code="cG5n" recovery_codes={null} trusted_devices={[]} />);

        expect(screen.getByAltText('Two-factor authentication QR code')).toBeInTheDocument();
        expect(screen.getByLabelText('Authentication code')).toBeInTheDocument();
        expect(screen.getByRole('button', { name: 'Confirm' })).toBeInTheDocument();
        expect(screen.getByRole('button', { name: 'Cancel setup' })).toBeInTheDocument();
    });

    it('lists recovery codes and requires a password to disable once enabled', () => {
        render(
            <TwoFactor enabled secret={null} qr_code={null} recovery_codes={['aaaaa-bbbbb']} trusted_devices={[]} />,
        );

        expect(screen.getByText('aaaaa-bbbbb')).toBeInTheDocument();
        expect(screen.getAllByLabelText('Current password')).toHaveLength(2);
        expect(screen.getByRole('button', { name: 'Disable' })).toBeInTheDocument();
    });

    it('lists trusted devices and marks the current one', () => {
        render(
            <TwoFactor
                enabled
                secret={null}
                qr_code={null}
                recovery_codes={null}
                trusted_devices={[
                    { id: 1, name: 'Mac / Chrome', last_used_at: '2026-12-19T00:00:00Z', current: true },
                    { id: 2, name: 'iPhone / Safari', last_used_at: '2026-12-10T00:00:00Z', current: false },
                ]}
            />,
        );

        expect(screen.getByText('iPhone / Safari')).toBeInTheDocument();
        expect(screen.getByText('(This device)')).toBeInTheDocument();
        expect(screen.getAllByRole('button', { name: 'Remove' })).toHaveLength(2);
    });
});
