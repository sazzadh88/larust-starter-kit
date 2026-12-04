import { Form } from '@inertiajs/react';
import { useState } from 'react';

import Field, { SubmitButton } from '@/components/Field';
import AuthLayout from '@/layouts/AuthLayout';

export default function TwoFactorChallenge() {
    const [usingRecoveryCode, setUsingRecoveryCode] = useState(false);

    return (
        <AuthLayout
            title={usingRecoveryCode ? 'Recovery code' : 'Authentication code'}
            description={
                usingRecoveryCode
                    ? 'Please confirm access to your account by entering one of your emergency recovery codes.'
                    : 'Enter the authentication code provided by your authenticator application.'
            }
        >
            <Form action="/two-factor-challenge" method="post" resetOnError className="grid gap-4">
                {({ errors, processing }) => (
                    <>
                        {usingRecoveryCode ? (
                            <Field
                                key="recovery_code"
                                label="Recovery code"
                                name="recovery_code"
                                autoComplete="one-time-code"
                                required
                                autoFocus
                                error={errors.recovery_code}
                            />
                        ) : (
                            <Field
                                key="code"
                                label="Code"
                                name="code"
                                inputMode="numeric"
                                autoComplete="one-time-code"
                                maxLength={6}
                                required
                                autoFocus
                                error={errors.code}
                            />
                        )}
                        <SubmitButton processing={processing}>Continue</SubmitButton>
                    </>
                )}
            </Form>
            <button
                type="button"
                onClick={() => setUsingRecoveryCode(!usingRecoveryCode)}
                className="text-center text-sm font-medium text-[#1b1b18] underline underline-offset-4"
            >
                {usingRecoveryCode ? 'Use an authentication code' : 'Use a recovery code'}
            </button>
        </AuthLayout>
    );
}
