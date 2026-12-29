import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vite-plus/test';

describe('smoke', () => {
    it('renders', () => {
        render(<h1>Hello</h1>);
        expect(screen.getByText('Hello')).toBeInTheDocument();
    });
});
