import { Form, usePage } from '@inertiajs/react';

import Field, { SubmitButton } from '@/components/Field';
import SettingsLayout, { Section } from '@/layouts/SettingsLayout';

export default function Profile() {
    const { user } = usePage().props.auth;

    return (
        <SettingsLayout title="Profile settings">
            <Section title="Profile information" description="Update your name and email address">
                <Form
                    action="/settings/profile"
                    method="patch"
                    options={{ preserveScroll: true }}
                    className="grid gap-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field
                                label="Name"
                                name="name"
                                defaultValue={user?.name}
                                autoComplete="name"
                                required
                                error={errors.name}
                            />
                            <Field
                                label="Email"
                                name="email"
                                type="email"
                                defaultValue={user?.email}
                                autoComplete="username"
                                required
                                error={errors.email}
                            />
                            <div className="w-32">
                                <SubmitButton processing={processing}>Save</SubmitButton>
                            </div>
                        </>
                    )}
                </Form>
            </Section>

            <Section
                title="Delete account"
                description="Delete your account and all of its resources. This cannot be undone."
            >
                <Form
                    action="/settings/profile"
                    method="delete"
                    options={{ preserveScroll: true }}
                    resetOnError
                    className="grid gap-4 rounded-lg border border-red-200 bg-red-50 p-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field
                                label="Confirm with your password"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                required
                                error={errors.password}
                            />
                            <button
                                type="submit"
                                disabled={processing}
                                className="w-fit rounded-md bg-red-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-700 disabled:opacity-50"
                            >
                                Delete account
                            </button>
                        </>
                    )}
                </Form>
            </Section>
        </SettingsLayout>
    );
}
