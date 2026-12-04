<script setup lang="ts">
import { Form } from '@inertiajs/vue3';

import Field from '@/components/Field.vue';
import SubmitButton from '@/components/SubmitButton.vue';
import TextLink from '@/components/TextLink.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
</script>

<template>
    <AuthLayout title="Forgot password" description="Enter your email to receive a password reset link">
        <Form action="/forgot-password" method="post" class="grid gap-4" #default="{ errors, processing }">
            <Field
                label="Email"
                name="email"
                type="email"
                autocomplete="username"
                required
                autofocus
                :error="errors.email"
            />
            <SubmitButton :processing="processing">Email password reset link</SubmitButton>
        </Form>
        <p class="text-center text-sm">Or, return to <TextLink href="/login">log in</TextLink></p>
    </AuthLayout>
</template>
