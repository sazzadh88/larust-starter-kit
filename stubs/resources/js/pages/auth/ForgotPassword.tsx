import { Form } from '@inertiajs/react';

import Field, { SubmitButton } from '@/components/Field';
import AuthLayout, { TextLink } from '@/layouts/AuthLayout';

export default function ForgotPassword() {
    return (
        <AuthLayout title="Forgot password" description="Enter your email to receive a password reset link">
            <Form action="/forgot-password" method="post" className="grid gap-4">
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="username"
                            required
                            autoFocus
                            error={errors.email}
                        />
                        <SubmitButton processing={processing}>Email password reset link</SubmitButton>
                    </>
                )}
            </Form>
            <p className="text-center text-sm">
                Or, return to <TextLink href="/login">log in</TextLink>
            </p>
        </AuthLayout>
    );
}
