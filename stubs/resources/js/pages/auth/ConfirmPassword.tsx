import { Form } from '@inertiajs/react';

import Field, { SubmitButton } from '@/components/Field';
import AuthLayout from '@/layouts/AuthLayout';

export default function ConfirmPassword() {
    return (
        <AuthLayout
            title="Confirm your password"
            description="This is a secure area of the application. Please confirm your password before continuing."
        >
            <Form action="/confirm-password" method="post" resetOnSuccess={['password']} className="grid gap-4">
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            autoFocus
                            error={errors.password}
                        />
                        <SubmitButton processing={processing}>Confirm password</SubmitButton>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
