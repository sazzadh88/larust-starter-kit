<script setup lang="ts">
import { Form } from '@inertiajs/vue3';

import Field from '@/components/Field.vue';
import SubmitButton from '@/components/SubmitButton.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';

defineProps<{
    token: string;
    email: string;
}>();
</script>

<template>
    <AuthLayout title="Reset password" description="Please enter your new password below">
        <Form
            action="/reset-password"
            method="post"
            :reset-on-success="['password', 'password_confirmation']"
            class="grid gap-4"
            #default="{ errors, processing }"
        >
            <input type="hidden" name="token" :value="token" />
            <Field
                label="Email"
                name="email"
                type="email"
                autocomplete="username"
                :value="email"
                readonly
                :error="errors.email"
            />
            <Field
                label="Password"
                name="password"
                type="password"
                autocomplete="new-password"
                required
                autofocus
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
            <SubmitButton :processing="processing">Reset password</SubmitButton>
        </Form>
    </AuthLayout>
</template>
