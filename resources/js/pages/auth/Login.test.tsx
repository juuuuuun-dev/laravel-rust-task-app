import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vite-plus/test';
import Login from './Login';

vi.mock('@inertiajs/react', async (importOriginal) => ({
    ...(await importOriginal()),
    Head: () => null,
}));

describe('auth/Login', () => {
    it('renders the login form with a link to register', () => {
        render(<Login />);

        expect(screen.getByRole('heading', { name: 'Log in' })).toBeInTheDocument();
        expect(screen.getByLabelText('Email')).toBeInTheDocument();
        expect(screen.getByLabelText('Password')).toBeInTheDocument();
        expect(screen.getByRole('link', { name: 'Register' })).toHaveAttribute('href', '/register');
    });
});
