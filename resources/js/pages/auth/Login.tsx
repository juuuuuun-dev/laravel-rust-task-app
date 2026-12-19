import { Form, Head, Link } from '@inertiajs/react';

const inputClass =
    'mt-1 w-full rounded-md border border-neutral-300 px-3 py-2 text-sm focus:border-neutral-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-neutral-900';

export default function Login() {
    return (
        <>
            <Head title="Log in" />
            <main className="mx-auto max-w-sm px-4 py-10">
                <h1 className="text-2xl font-bold text-neutral-900">Log in</h1>

                <Form action="/login" method="post" resetOnSuccess={['password']} className="mt-6 space-y-4">
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <label htmlFor="email" className="text-sm font-medium text-neutral-900">
                                    Email
                                </label>
                                <input
                                    id="email"
                                    type="email"
                                    name="email"
                                    autoComplete="email"
                                    required
                                    aria-invalid={Boolean(errors.email)}
                                    aria-describedby={errors.email ? 'email-error' : undefined}
                                    className={inputClass}
                                />
                                {errors.email && (
                                    <p id="email-error" className="mt-2 text-sm text-red-600">
                                        {errors.email}
                                    </p>
                                )}
                            </div>

                            <div>
                                <label htmlFor="password" className="text-sm font-medium text-neutral-900">
                                    Password
                                </label>
                                <input
                                    id="password"
                                    type="password"
                                    name="password"
                                    autoComplete="current-password"
                                    required
                                    aria-invalid={Boolean(errors.password)}
                                    aria-describedby={errors.password ? 'password-error' : undefined}
                                    className={inputClass}
                                />
                                {errors.password && (
                                    <p id="password-error" className="mt-2 text-sm text-red-600">
                                        {errors.password}
                                    </p>
                                )}
                            </div>

                            <label className="flex items-center gap-2 text-sm text-neutral-700">
                                <input type="checkbox" name="remember" value="true" />
                                Remember me
                            </label>

                            <button
                                type="submit"
                                disabled={processing}
                                className="w-full rounded-md bg-neutral-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                            >
                                Log in
                            </button>
                        </>
                    )}
                </Form>

                <p className="mt-6 text-sm text-neutral-500">
                    No account yet?{' '}
                    <Link href="/register" className="text-neutral-900 underline">
                        Register
                    </Link>
                </p>
            </main>
        </>
    );
}
