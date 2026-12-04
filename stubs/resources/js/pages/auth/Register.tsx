import { Form } from '@inertiajs/react';

import Field, { SubmitButton } from '@/components/Field';
import AuthLayout, { TextLink } from '@/layouts/AuthLayout';

export default function Register() {
    return (
        <AuthLayout title="Create an account" description="Enter your details below to create your account">
            <Form
                action="/register"
                method="post"
                resetOnSuccess={['password', 'password_confirmation']}
                className="grid gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="Name" name="name" autoComplete="name" required autoFocus error={errors.name} />
                        <Field
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="email"
                            required
                            error={errors.email}
                        />
                        <Field
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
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
                        <SubmitButton processing={processing}>Create account</SubmitButton>
                    </>
                )}
            </Form>
            <p className="text-center text-sm">
                Already have an account? <TextLink href="/login">Log in</TextLink>
            </p>
        </AuthLayout>
    );
}
