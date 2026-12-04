import { Form } from '@inertiajs/react';

import Field, { SubmitButton } from '@/components/Field';
import AuthLayout, { TextLink } from '@/layouts/AuthLayout';

export default function Login() {
    return (
        <AuthLayout title="Log in to your account" description="Enter your email and password below to log in">
            <Form action="/login" method="post" resetOnSuccess={['password']} className="grid gap-4">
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
                        <Field
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />
                        <div className="flex items-center justify-between text-sm">
                            <label className="flex items-center gap-2">
                                <input type="checkbox" name="remember" value="true" />
                                Remember me
                            </label>
                            <TextLink href="/forgot-password">Forgot password?</TextLink>
                        </div>
                        <SubmitButton processing={processing}>Log in</SubmitButton>
                    </>
                )}
            </Form>
            <p className="text-center text-sm">
                Don't have an account? <TextLink href="/register">Sign up</TextLink>
            </p>
        </AuthLayout>
    );
}
