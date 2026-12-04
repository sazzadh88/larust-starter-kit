<script setup lang="ts">
import { Form } from '@inertiajs/vue3';

import Field from '@/components/Field.vue';
import SubmitButton from '@/components/SubmitButton.vue';
import SettingsLayout from '@/layouts/SettingsLayout.vue';
import SettingsSection from '@/layouts/SettingsSection.vue';

defineProps<{
    enabled: boolean;
    qrCodeSvg: string | null;
    setupKey: string | null;
    recoveryCodes: string[] | null;
}>();

const secondaryButton =
    'w-fit rounded-md border border-[#19140035] px-4 py-2 text-sm font-medium text-[#1b1b18] transition hover:border-[#1915014a] disabled:opacity-50';
</script>

<template>
    <SettingsLayout title="Two-factor authentication">
        <SettingsSection
            title="Two-factor authentication"
            description="Add additional security to your account with a code from an authenticator app when you log in"
        >
            <p v-if="enabled" class="w-fit rounded-md bg-green-50 px-3 py-1 text-sm font-medium text-green-700">
                Enabled
            </p>

            <Form
                v-if="!enabled && !setupKey"
                action="/settings/two-factor"
                method="post"
                :options="{ preserveScroll: true }"
                #default="{ processing }"
            >
                <div class="w-48">
                    <SubmitButton :processing="processing">Enable 2FA</SubmitButton>
                </div>
            </Form>

            <div v-if="!enabled && setupKey" class="grid gap-4">
                <p class="text-sm">
                    Scan this QR code with your authenticator app, or enter the setup key, then enter the 6-digit code
                    it shows.
                </p>
                <div
                    v-if="qrCodeSvg"
                    class="w-fit rounded-lg border border-[#19140035] bg-white p-3"
                    v-html="qrCodeSvg"
                />
                <p class="text-sm">
                    Setup key:
                    <code class="rounded bg-zinc-100 px-1.5 py-0.5 font-mono text-[#1b1b18]">{{ setupKey }}</code>
                </p>
                <Form
                    action="/settings/two-factor/confirmation"
                    method="post"
                    :options="{ preserveScroll: true }"
                    reset-on-error
                    class="grid gap-4"
                    #default="{ errors, processing }"
                >
                    <Field
                        label="Code"
                        name="code"
                        inputmode="numeric"
                        autocomplete="one-time-code"
                        maxlength="6"
                        required
                        :error="errors.code"
                    />
                    <div class="w-40">
                        <SubmitButton :processing="processing">Confirm</SubmitButton>
                    </div>
                </Form>
            </div>

            <Form
                v-if="enabled"
                action="/settings/two-factor"
                method="delete"
                :options="{ preserveScroll: true }"
                #default="{ processing }"
            >
                <button
                    type="submit"
                    :disabled="processing"
                    class="w-fit rounded-md bg-red-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-700 disabled:opacity-50"
                >
                    Disable 2FA
                </button>
            </Form>
        </SettingsSection>

        <SettingsSection
            v-if="recoveryCodes"
            title="Recovery codes"
            description="Store these codes in a secure password manager. Each one can be used once to log in if you lose your authenticator device."
        >
            <ul class="grid gap-1 rounded-lg bg-zinc-100 p-4 font-mono text-sm text-[#1b1b18] sm:grid-cols-2">
                <li v-for="code in recoveryCodes" :key="code">{{ code }}</li>
            </ul>
            <Form
                action="/settings/two-factor/recovery-codes"
                method="post"
                :options="{ preserveScroll: true }"
                #default="{ processing }"
            >
                <button type="submit" :disabled="processing" :class="secondaryButton">Regenerate recovery codes</button>
            </Form>
        </SettingsSection>
    </SettingsLayout>
</template>
