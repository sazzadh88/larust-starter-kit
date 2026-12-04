import { Form } from '@inertiajs/react';

import Field, { SubmitButton } from '@/components/Field';
import AuthLayout from '@/layouts/AuthLayout';

interface Props {
    token: string;
    email: string;
}

export default function ResetPassword({ token, email }: Props) {
    return (
        <AuthLayout title="Reset password" description="Please enter your new password below">
            <Form
                action="/reset-password"
                method="post"
                resetOnSuccess={['password', 'password_confirmation']}
                className="grid gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="token" value={token} />
                        <Field
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="username"
                            value={email}
                            readOnly
                            error={errors.email}
                        />
                        <Field
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
                            autoFocus
                            error={errors.password}
                        />
                        <Field
                            label="Confirm password"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password_confirmation}
                        />
                        <SubmitButton processing={processing}>Reset password</SubmitButton>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
