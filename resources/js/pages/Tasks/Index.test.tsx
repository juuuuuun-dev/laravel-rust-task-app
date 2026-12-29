import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vite-plus/test';
import Index from './Index';

vi.mock('@inertiajs/react', async (importOriginal) => ({
    ...(await importOriginal()),
    Head: () => null,
    usePage: () => ({ props: { auth: { user: { id: 1, name: 'Taylor', email: 'taylor@example.com' } } } }),
}));

describe('Tasks/Index', () => {
    it('renders the task list and weather summary', () => {
        render(
            <Index
                tasks={[
                    { id: 1, title: 'Buy milk', description: null, completed: false },
                    { id: 2, title: 'Write report', description: 'Due Friday', completed: true },
                ]}
                weather={{ temperature: 18.4, high: 20.1, low: 12.9, description: 'Clear', icon: '☀️' }}
            />,
        );

        expect(screen.getByRole('heading', { name: 'Tasks' })).toBeInTheDocument();
        expect(screen.getByText(/Tokyo 18°C/)).toBeInTheDocument();
        expect(screen.getByText('Buy milk')).toBeInTheDocument();
        expect(screen.getByText('Write report')).toBeInTheDocument();
        expect(screen.getByText('Due Friday')).toBeInTheDocument();
    });

    it('shows the signed-in user and a log out button', () => {
        render(<Index tasks={[]} weather={null} />);

        expect(screen.getByText('Taylor')).toBeInTheDocument();
        expect(screen.getByRole('button', { name: 'Log out' })).toBeInTheDocument();
    });

    it('marks completed tasks visually', () => {
        render(<Index tasks={[{ id: 1, title: 'Done task', description: null, completed: true }]} weather={null} />);

        expect(screen.getByRole('button', { name: 'Done task' })).toHaveAttribute('aria-pressed', 'true');
    });
});
