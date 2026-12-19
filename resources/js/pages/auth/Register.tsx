import { Form, Head, Link } from '@inertiajs/react';

const inputClass =
    'mt-1 w-full rounded-md border border-neutral-300 px-3 py-2 text-sm focus:border-neutral-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-neutral-900';

type FieldProps = {
    name: string;
    label: string;
    type?: string;
    autoComplete: string;
    error?: string;
};

function Field({ name, label, type = 'text', autoComplete, error }: FieldProps) {
    return (
        <div>
            <label htmlFor={name} className="text-sm font-medium text-neutral-900">
                {label}
            </label>
            <input
                id={name}
                type={type}
                name={name}
                autoComplete={autoComplete}
                required
                aria-invalid={Boolean(error)}
                aria-describedby={error ? `${name}-error` : undefined}
                className={inputClass}
            />
            {error && (
                <p id={`${name}-error`} className="mt-2 text-sm text-red-600">
                    {error}
                </p>
            )}
        </div>
    );
}

export default function Register() {
    return (
        <>
            <Head title="Register" />
            <main className="mx-auto max-w-sm px-4 py-10">
                <h1 className="text-2xl font-bold text-neutral-900">Register</h1>

                <Form
                    action="/register"
                    method="post"
                    resetOnSuccess={['password', 'password_confirmation']}
                    className="mt-6 space-y-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field name="name" label="Name" autoComplete="name" error={errors.name} />
                            <Field name="email" label="Email" type="email" autoComplete="email" error={errors.email} />
                            <Field
                                name="password"
                                label="Password"
                                type="password"
                                autoComplete="new-password"
                                error={errors.password}
                            />
                            <Field
                                name="password_confirmation"
                                label="Confirm password"
                                type="password"
                                autoComplete="new-password"
                                error={errors.password_confirmation}
                            />

                            <button
                                type="submit"
                                disabled={processing}
                                className="w-full rounded-md bg-neutral-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                            >
                                Register
                            </button>
                        </>
                    )}
                </Form>

                <p className="mt-6 text-sm text-neutral-500">
                    Already registered?{' '}
                    <Link href="/login" className="text-neutral-900 underline">
                        Log in
                    </Link>
                </p>
            </main>
        </>
    );
}
