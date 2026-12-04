<script setup lang="ts">
import { Form } from '@inertiajs/vue3';

import Field from '@/components/Field.vue';
import SubmitButton from '@/components/SubmitButton.vue';
import TextLink from '@/components/TextLink.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
</script>

<template>
    <AuthLayout title="Log in to your account" description="Enter your email and password below to log in">
        <Form
            action="/login"
            method="post"
            :reset-on-success="['password']"
            class="grid gap-4"
            #default="{ errors, processing }"
        >
            <Field
                label="Email"
                name="email"
                type="email"
                autocomplete="username"
                required
                autofocus
                :error="errors.email"
            />
            <Field
                label="Password"
                name="password"
                type="password"
                autocomplete="current-password"
                required
                :error="errors.password"
            />
            <div class="flex items-center justify-between text-sm">
                <label class="flex items-center gap-2">
                    <input type="checkbox" name="remember" value="true" />
                    Remember me
                </label>
                <TextLink href="/forgot-password">Forgot password?</TextLink>
            </div>
            <SubmitButton :processing="processing">Log in</SubmitButton>
        </Form>
        <p class="text-center text-sm">Don't have an account? <TextLink href="/register">Sign up</TextLink></p>
    </AuthLayout>
</template>
