import { Form } from '@inertiajs/react';

import Field, { SubmitButton } from '@/components/Field';
import SettingsLayout, { Section } from '@/layouts/SettingsLayout';

interface Props {
    enabled: boolean;
    qrCodeSvg: string | null;
    setupKey: string | null;
    recoveryCodes: string[] | null;
}

const secondaryButton =
    'w-fit rounded-md border border-[#19140035] px-4 py-2 text-sm font-medium text-[#1b1b18] transition hover:border-[#1915014a] disabled:opacity-50';

export default function TwoFactor({ enabled, qrCodeSvg, setupKey, recoveryCodes }: Props) {
    return (
        <SettingsLayout title="Two-factor authentication">
            <Section
                title="Two-factor authentication"
                description="Add additional security to your account with a code from an authenticator app when you log in"
            >
                {enabled && (
                    <p className="w-fit rounded-md bg-green-50 px-3 py-1 text-sm font-medium text-green-700">Enabled</p>
                )}

                {!enabled && !setupKey && (
                    <Form action="/settings/two-factor" method="post" options={{ preserveScroll: true }}>
                        {({ processing }) => (
                            <div className="w-48">
                                <SubmitButton processing={processing}>Enable 2FA</SubmitButton>
                            </div>
                        )}
                    </Form>
                )}

                {!enabled && setupKey && (
                    <div className="grid gap-4">
                        <p className="text-sm">
                            Scan this QR code with your authenticator app, or enter the setup key, then enter the
                            6-digit code it shows.
                        </p>
                        {qrCodeSvg && (
                            <div
                                className="w-fit rounded-lg border border-[#19140035] bg-white p-3"
                                dangerouslySetInnerHTML={{ __html: qrCodeSvg }}
                            />
                        )}
                        <p className="text-sm">
                            Setup key:{' '}
                            <code className="rounded bg-zinc-100 px-1.5 py-0.5 font-mono text-[#1b1b18]">
                                {setupKey}
                            </code>
                        </p>
                        <Form
                            action="/settings/two-factor/confirmation"
                            method="post"
                            options={{ preserveScroll: true }}
                            resetOnError
                            className="grid gap-4"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <Field
                                        label="Code"
                                        name="code"
                                        inputMode="numeric"
                                        autoComplete="one-time-code"
                                        maxLength={6}
                                        required
                                        error={errors.code}
                                    />
                                    <div className="w-40">
                                        <SubmitButton processing={processing}>Confirm</SubmitButton>
                                    </div>
                                </>
                            )}
                        </Form>
                    </div>
                )}

                {enabled && (
                    <Form action="/settings/two-factor" method="delete" options={{ preserveScroll: true }}>
                        {({ processing }) => (
                            <button
                                type="submit"
                                disabled={processing}
                                className="w-fit rounded-md bg-red-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-700 disabled:opacity-50"
                            >
                                Disable 2FA
                            </button>
                        )}
                    </Form>
                )}
            </Section>

            {recoveryCodes && (
                <Section
                    title="Recovery codes"
                    description="Store these codes in a secure password manager. Each one can be used once to log in if you lose your authenticator device."
                >
                    <ul className="grid gap-1 rounded-lg bg-zinc-100 p-4 font-mono text-sm text-[#1b1b18] sm:grid-cols-2">
                        {recoveryCodes.map((code) => (
                            <li key={code}>{code}</li>
                        ))}
                    </ul>
                    <Form action="/settings/two-factor/recovery-codes" method="post" options={{ preserveScroll: true }}>
                        {({ processing }) => (
                            <button type="submit" disabled={processing} className={secondaryButton}>
                                Regenerate recovery codes
                            </button>
                        )}
                    </Form>
                </Section>
            )}
        </SettingsLayout>
    );
}
