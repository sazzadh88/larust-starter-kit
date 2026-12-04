import { Form } from '@inertiajs/react';

import Field, { SubmitButton } from '@/components/Field';
import SettingsLayout, { Section } from '@/layouts/SettingsLayout';

export default function Password() {
    return (
        <SettingsLayout title="Password settings">
            <Section title="Update password" description="Use a long, random password to keep your account secure">
                <Form
                    action="/settings/password"
                    method="put"
                    options={{ preserveScroll: true }}
                    resetOnSuccess
                    resetOnError={['password', 'password_confirmation', 'current_password']}
                    className="grid gap-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field
                                label="Current password"
                                name="current_password"
                                type="password"
                                autoComplete="current-password"
                                required
                                error={errors.current_password}
                            />
                            <Field
                                label="New password"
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
                            <div className="w-40">
                                <SubmitButton processing={processing}>Save password</SubmitButton>
                            </div>
                        </>
                    )}
                </Form>
            </Section>
        </SettingsLayout>
    );
}
