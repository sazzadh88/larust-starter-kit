<script setup lang="ts">
import { Form } from '@inertiajs/vue3';

import Field from '@/components/Field.vue';
import SubmitButton from '@/components/SubmitButton.vue';
import TextLink from '@/components/TextLink.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
</script>

<template>
    <AuthLayout title="Create an account" description="Enter your details below to create your account">
        <Form
            action="/register"
            method="post"
            :reset-on-success="['password', 'password_confirmation']"
            class="grid gap-4"
            #default="{ errors, processing }"
        >
            <Field label="Name" name="name" autocomplete="name" required autofocus :error="errors.name" />
            <Field label="Email" name="email" type="email" autocomplete="email" required :error="errors.email" />
            <Field
                label="Password"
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
            <SubmitButton :processing="processing">Create account</SubmitButton>
        </Form>
        <p class="text-center text-sm">Already have an account? <TextLink href="/login">Log in</TextLink></p>
    </AuthLayout>
</template>
