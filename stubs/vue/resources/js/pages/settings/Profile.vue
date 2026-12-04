<script setup lang="ts">
import { Form, usePage } from '@inertiajs/vue3';

import Field from '@/components/Field.vue';
import SubmitButton from '@/components/SubmitButton.vue';
import SettingsLayout from '@/layouts/SettingsLayout.vue';
import SettingsSection from '@/layouts/SettingsSection.vue';

const page = usePage();
</script>

<template>
    <SettingsLayout title="Profile settings">
        <SettingsSection title="Profile information" description="Update your name and email address">
            <Form
                action="/settings/profile"
                method="patch"
                :options="{ preserveScroll: true }"
                class="grid gap-4"
                #default="{ errors, processing }"
            >
                <Field
                    label="Name"
                    name="name"
                    :value="page.props.auth.user?.name"
                    autocomplete="name"
                    required
                    :error="errors.name"
                />
                <Field
                    label="Email"
                    name="email"
                    type="email"
                    :value="page.props.auth.user?.email"
                    autocomplete="username"
                    required
                    :error="errors.email"
                />
                <div class="w-32">
                    <SubmitButton :processing="processing">Save</SubmitButton>
                </div>
            </Form>
        </SettingsSection>

        <SettingsSection
            title="Delete account"
            description="Delete your account and all of its resources. This cannot be undone."
        >
            <Form
                action="/settings/profile"
                method="delete"
                :options="{ preserveScroll: true }"
                reset-on-error
                class="grid gap-4 rounded-lg border border-red-200 bg-red-50 p-4"
                #default="{ errors, processing }"
            >
                <Field
                    label="Confirm with your password"
                    name="password"
                    type="password"
                    autocomplete="current-password"
                    required
                    :error="errors.password"
                />
                <button
                    type="submit"
                    :disabled="processing"
                    class="w-fit rounded-md bg-red-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-700 disabled:opacity-50"
                >
                    Delete account
                </button>
            </Form>
        </SettingsSection>
    </SettingsLayout>
</template>
