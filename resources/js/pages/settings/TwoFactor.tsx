import { Form, Head, Link } from '@inertiajs/react';

const inputClass =
    'mt-1 w-full rounded-md border border-neutral-300 px-3 py-2 text-sm focus:border-neutral-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-neutral-900';
const primaryButton = 'rounded-md bg-neutral-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50';

type TrustedDevice = {
    id: number;
    name: string;
    last_used_at: string;
    current: boolean;
};

type Props = {
    enabled: boolean;
    secret: string | null;
    qr_code: string | null;
    recovery_codes: string[] | null;
    trusted_devices: TrustedDevice[];
};

function RecoveryCodes({ codes }: { codes: string[] }) {
    return (
        <section className="mt-6 rounded-md border border-neutral-300 p-4">
            <h2 className="text-sm font-medium text-neutral-900">Recovery codes</h2>
            <p className="mt-1 text-sm text-neutral-500">
                Store these somewhere safe. Each code works once and they will not be shown again.
            </p>
            <ul className="mt-3 grid grid-cols-2 gap-1 font-mono text-sm text-neutral-900">
                {codes.map((code) => (
                    <li key={code}>{code}</li>
                ))}
            </ul>
        </section>
    );
}

function TrustedDevices({ devices }: { devices: TrustedDevice[] }) {
    return (
        <section>
            <h2 className="text-sm font-medium text-neutral-900">Trusted devices</h2>
            {devices.length === 0 ? (
                <p className="mt-1 text-sm text-neutral-500">
                    No trusted devices. Choose "Trust this device" when you log in to skip the code for 30 days.
                </p>
            ) : (
                <ul className="mt-2 divide-y divide-neutral-200 rounded-md border border-neutral-300">
                    {devices.map((device) => (
                        <li key={device.id} className="flex items-center justify-between gap-4 px-4 py-3 text-sm">
                            <div>
                                <p className="text-neutral-900">
                                    {device.name}
                                    {device.current && <span className="ml-2 text-neutral-500">(This device)</span>}
                                </p>
                                <p className="text-neutral-500">
                                    Last used {new Date(device.last_used_at).toLocaleDateString()}
                                </p>
                            </div>
                            <Form action={`/settings/trusted-devices/${device.id}`} method="delete">
                                {({ processing }) => (
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="text-red-600 underline disabled:opacity-50"
                                    >
                                        Remove
                                    </button>
                                )}
                            </Form>
                        </li>
                    ))}
                </ul>
            )}
        </section>
    );
}

function PasswordField({ id, error }: { id: string; error?: string }) {
    return (
        <>
            <label htmlFor={id} className="text-sm font-medium text-neutral-900">
                Current password
            </label>
            <input
                id={id}
                type="password"
                name="current_password"
                autoComplete="current-password"
                required
                aria-invalid={Boolean(error)}
                aria-describedby={error ? `${id}-error` : undefined}
                className={inputClass}
            />
            {error && (
                <p id={`${id}-error`} className="mt-2 text-sm text-red-600">
                    {error}
                </p>
            )}
        </>
    );
}

function DisableForm({ label }: { label: string }) {
    return (
        <Form action="/settings/two-factor" method="delete" resetOnSuccess>
            {({ errors, processing }) => (
                <>
                    <PasswordField id="disable_password" error={errors.current_password} />
                    <button
                        type="submit"
                        disabled={processing}
                        className="mt-4 rounded-md border border-red-600 px-4 py-2 text-sm font-medium text-red-600 disabled:opacity-50"
                    >
                        {label}
                    </button>
                </>
            )}
        </Form>
    );
}

export default function TwoFactor({ enabled, secret, qr_code, recovery_codes, trusted_devices }: Props) {
    const pending = !enabled && secret !== null;

    return (
        <>
            <Head title="Two-factor authentication" />
            <main className="mx-auto max-w-xl px-4 py-10">
                <h1 className="text-2xl font-bold text-neutral-900">Two-factor authentication</h1>
                <p className="mt-1 text-sm text-neutral-500">
                    <Link href="/tasks" className="underline">
                        Back to tasks
                    </Link>
                </p>

                {recovery_codes && recovery_codes.length > 0 && <RecoveryCodes codes={recovery_codes} />}

                {!enabled && !pending && (
                    <Form action="/settings/two-factor" method="post" className="mt-6">
                        {({ processing }) => (
                            <>
                                <p className="text-sm text-neutral-700">
                                    Two-factor authentication is off. Turn it on to require a code from your
                                    authenticator app when you log in.
                                </p>
                                <button type="submit" disabled={processing} className={`mt-4 ${primaryButton}`}>
                                    Enable
                                </button>
                            </>
                        )}
                    </Form>
                )}

                {pending && (
                    <section className="mt-6 space-y-4">
                        <p className="text-sm text-neutral-700">
                            Scan this QR code with your authenticator app, then enter the 6-digit code to finish.
                        </p>
                        {qr_code && (
                            <img
                                src={`data:image/png;base64,${qr_code}`}
                                alt="Two-factor authentication QR code"
                                className="h-48 w-48"
                            />
                        )}
                        <p className="text-sm text-neutral-500">
                            Can't scan? Enter this key instead:{' '}
                            <span className="font-mono text-neutral-900">{secret}</span>
                        </p>
                        <Form action="/settings/two-factor/confirmation" method="post" resetOnSuccess>
                            {({ errors, processing }) => (
                                <>
                                    <label htmlFor="code" className="text-sm font-medium text-neutral-900">
                                        Authentication code
                                    </label>
                                    <input
                                        id="code"
                                        type="text"
                                        name="code"
                                        inputMode="numeric"
                                        autoComplete="one-time-code"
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
                                    <button type="submit" disabled={processing} className={`mt-4 ${primaryButton}`}>
                                        Confirm
                                    </button>
                                </>
                            )}
                        </Form>
                        <DisableForm label="Cancel setup" />
                    </section>
                )}

                {enabled && (
                    <section className="mt-6 space-y-6">
                        <p className="text-sm text-neutral-700">Two-factor authentication is on.</p>

                        <Form action="/settings/two-factor/recovery-codes" method="post" resetOnSuccess>
                            {({ errors, processing }) => (
                                <>
                                    <PasswordField id="regenerate_password" error={errors.current_password} />
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="mt-4 text-sm text-neutral-900 underline disabled:opacity-50"
                                    >
                                        Regenerate recovery codes
                                    </button>
                                </>
                            )}
                        </Form>

                        <TrustedDevices devices={trusted_devices} />

                        <DisableForm label="Disable" />
                    </section>
                )}
            </main>
        </>
    );
}
