<script setup lang="ts">
import { Form } from '@inertiajs/vue3';

import Field from '@/components/Field.vue';
import SubmitButton from '@/components/SubmitButton.vue';
import SettingsLayout from '@/layouts/SettingsLayout.vue';
import SettingsSection from '@/layouts/SettingsSection.vue';
</script>

<template>
    <SettingsLayout title="Password settings">
        <SettingsSection title="Update password" description="Use a long, random password to keep your account secure">
            <Form
                action="/settings/password"
                method="put"
                :options="{ preserveScroll: true }"
                reset-on-success
                :reset-on-error="['password', 'password_confirmation', 'current_password']"
                class="grid gap-4"
                #default="{ errors, processing }"
            >
                <Field
                    label="Current password"
                    name="current_password"
                    type="password"
                    autocomplete="current-password"
                    required
                    :error="errors.current_password"
                />
                <Field
                    label="New password"
                    name="password"
                    type="password"
                    autocomplete="new-password"
                    required
                    :error="errors.password"
                />
                <Field
                    label="Confirm password"
                    name="password_confirmation"
                    type="password"
                    autocomplete="new-password"
                    required
                    :error="errors.password_confirmation"
                />
                <div class="w-40">
                    <SubmitButton :processing="processing">Save password</SubmitButton>
                </div>
            </Form>
        </SettingsSection>
    </SettingsLayout>
</template>
