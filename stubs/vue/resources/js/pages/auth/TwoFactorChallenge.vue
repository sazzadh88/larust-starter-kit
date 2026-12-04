<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import { ref } from 'vue';

import Field from '@/components/Field.vue';
import SubmitButton from '@/components/SubmitButton.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';

const usingRecoveryCode = ref(false);
</script>

<template>
    <AuthLayout
        :title="usingRecoveryCode ? 'Recovery code' : 'Authentication code'"
        :description="
            usingRecoveryCode
                ? 'Please confirm access to your account by entering one of your emergency recovery codes.'
                : 'Enter the authentication code provided by your authenticator application.'
        "
    >
        <Form
            action="/two-factor-challenge"
            method="post"
            reset-on-error
            class="grid gap-4"
            #default="{ errors, processing }"
        >
            <Field
                v-if="usingRecoveryCode"
                key="recovery_code"
                label="Recovery code"
                name="recovery_code"
                autocomplete="one-time-code"
                required
                autofocus
                :error="errors.recovery_code"
            />
            <Field
                v-else
                key="code"
                label="Code"
                name="code"
                inputmode="numeric"
                autocomplete="one-time-code"
                maxlength="6"
                required
                autofocus
                :error="errors.code"
            />
            <SubmitButton :processing="processing">Continue</SubmitButton>
        </Form>
        <button
            type="button"
            class="text-center text-sm font-medium text-[#1b1b18] underline underline-offset-4"
            @click="usingRecoveryCode = !usingRecoveryCode"
        >
            {{ usingRecoveryCode ? 'Use an authentication code' : 'Use a recovery code' }}
        </button>
    </AuthLayout>
</template>
