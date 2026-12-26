import { resolvePage } from './resolvePage';

test('resolves a page component by its Inertia name', async () => {
    await expect(resolvePage('auth/Login')).resolves.toBeTypeOf('function');
});

test('does not treat the tests beside the pages as pages', async () => {
    await expect(resolvePage('auth/Login.test')).rejects.toThrow('Page not found: auth/Login.test');
});
