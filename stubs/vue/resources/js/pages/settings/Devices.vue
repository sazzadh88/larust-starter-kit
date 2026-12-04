<script setup lang="ts">
import { Form } from '@inertiajs/vue3';

import Field from '@/components/Field.vue';
import SettingsLayout from '@/layouts/SettingsLayout.vue';
import SettingsSection from '@/layouts/SettingsSection.vue';

interface Device {
    ipAddress: string | null;
    userAgent: string | null;
    lastActive: string;
    isCurrent: boolean;
}

defineProps<{
    devices: Device[];
}>();

const browsers: Record<string, string> = { Edg: 'Edge', OPR: 'Opera' };

function describe(userAgent: string | null) {
    if (!userAgent) return 'Unknown device';

    const browser = ['Edg', 'OPR', 'Firefox', 'Chrome', 'Safari'].find((name) => userAgent.includes(name)) ?? 'Browser';
    const platform =
        ['Windows', 'Android', 'iPhone', 'iPad', 'Mac OS', 'Linux'].find((name) => userAgent.includes(name)) ??
        'Unknown OS';

    return `${browsers[browser] ?? browser} on ${platform === 'Mac OS' ? 'macOS' : platform}`;
}
</script>

<template>
    <SettingsLayout title="Devices">
        <SettingsSection
            title="Browser sessions"
            description="Manage and log out your active sessions on other browsers and devices"
        >
            <p v-if="devices.length === 0" class="text-sm">
                No sessions are recorded. Session tracking needs SESSION_DRIVER=database.
            </p>
            <ul v-else class="grid gap-3">
                <li
                    v-for="(device, index) in devices"
                    :key="index"
                    class="grid gap-0.5 rounded-lg border border-[#19140035] px-4 py-3 text-sm"
                >
                    <span class="font-medium text-[#1b1b18]">{{ describe(device.userAgent) }}</span>
                    <span>
                        {{ device.ipAddress ?? 'Unknown IP' }} ·
                        <span v-if="device.isCurrent" class="font-medium text-green-700">This device</span>
                        <template v-else>Last active {{ device.lastActive }}</template>
                    </span>
                </li>
            </ul>
        </SettingsSection>

        <SettingsSection
            title="Log out other devices"
            description="Enter your password to log out of all your other browser sessions across all of your devices."
        >
            <Form
                action="/settings/devices"
                method="delete"
                :options="{ preserveScroll: true }"
                reset-on-success
                reset-on-error
                class="grid gap-4"
                #default="{ errors, processing }"
            >
                <Field
                    label="Password"
                    name="password"
                    type="password"
                    autocomplete="current-password"
                    required
                    :error="errors.password"
                />
                <button
                    type="submit"
                    :disabled="processing"
                    class="w-fit rounded-md bg-[#1b1b18] px-4 py-2 text-sm font-medium text-white transition hover:bg-black disabled:opacity-50"
                >
                    Log out other devices
                </button>
            </Form>
        </SettingsSection>
    </SettingsLayout>
</template>
