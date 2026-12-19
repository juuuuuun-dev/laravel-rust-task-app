import { Form, Head } from '@inertiajs/react';
import { useState } from 'react';

const inputClass =
    'mt-1 w-full rounded-md border border-neutral-300 px-3 py-2 text-sm focus:border-neutral-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-neutral-900';

export default function TwoFactorChallenge() {
    const [useRecoveryCode, setUseRecoveryCode] = useState(false);
    const field = useRecoveryCode ? 'recovery_code' : 'code';

    return (
        <>
            <Head title="Two-factor authentication" />
            <main className="mx-auto max-w-sm px-4 py-10">
                <h1 className="text-2xl font-bold text-neutral-900">Two-factor authentication</h1>
                <p className="mt-2 text-sm text-neutral-500">
                    {useRecoveryCode
                        ? 'Enter one of your emergency recovery codes.'
                        : 'Enter the 6-digit code from your authenticator app.'}
                </p>

                <Form key={field} action="/two-factor-challenge" method="post" className="mt-6 space-y-4">
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <label htmlFor={field} className="text-sm font-medium text-neutral-900">
                                    {useRecoveryCode ? 'Recovery code' : 'Authentication code'}
                                </label>
                                <input
                                    id={field}
                                    type="text"
                                    name={field}
                                    inputMode={useRecoveryCode ? 'text' : 'numeric'}
                                    autoComplete="one-time-code"
                                    autoFocus
                                    required
                                    aria-invalid={Boolean(errors.code)}
                                    aria-describedby={errors.code ? 'code-error' : undefined}
                                    className={inputClass}
                                />
                                {errors.code && (
                                    <p id="code-error" className="mt-2 text-sm text-red-600">
                                        {errors.code}
                                    </p>
                                )}
                            </div>

                            <label className="flex items-center gap-2 text-sm text-neutral-700">
                                <input type="checkbox" name="remember_device" value="true" />
                                Trust this device for 30 days
                            </label>

                            <button
                                type="submit"
                                disabled={processing}
                                className="w-full rounded-md bg-neutral-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                            >
                                Continue
                            </button>
                        </>
                    )}
                </Form>

                <button
                    type="button"
                    onClick={() => setUseRecoveryCode((value) => !value)}
                    className="mt-6 text-sm text-neutral-900 underline"
                >
                    {useRecoveryCode ? 'Use an authentication code' : 'Use a recovery code'}
                </button>
            </main>
        </>
    );
}
