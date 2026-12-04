<script setup lang="ts">
import { Form } from '@inertiajs/vue3';

import Field from '@/components/Field.vue';
import SubmitButton from '@/components/SubmitButton.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
</script>

<template>
    <AuthLayout
        title="Confirm your password"
        description="This is a secure area of the application. Please confirm your password before continuing."
    >
        <Form
            action="/confirm-password"
            method="post"
            :reset-on-success="['password']"
            class="grid gap-4"
            #default="{ errors, processing }"
        >
            <Field
                label="Password"
                name="password"
                type="password"
                autocomplete="current-password"
                required
                autofocus
                :error="errors.password"
            />
            <SubmitButton :processing="processing">Confirm password</SubmitButton>
        </Form>
    </AuthLayout>
</template>
