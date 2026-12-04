<script lang="ts">
    import { Form } from '@inertiajs/svelte';

    import Field from '@/components/Field.svelte';
    import SettingsLayout from '@/layouts/SettingsLayout.svelte';
    import Section from '@/layouts/SettingsSection.svelte';

    interface Device {
        ipAddress: string | null;
        userAgent: string | null;
        lastActive: string;
        isCurrent: boolean;
    }

    let { devices }: { devices: Device[] } = $props();

    function describe(userAgent: string | null) {
        if (!userAgent) return 'Unknown device';

        const names: Record<string, string> = { Edg: 'Edge', OPR: 'Opera' };
        const browser = ['Edg', 'OPR', 'Firefox', 'Chrome', 'Safari'].find((name) => userAgent.includes(name)) ?? 'Browser';
        const platform =
            ['Windows', 'Android', 'iPhone', 'iPad', 'Mac OS', 'Linux'].find((name) => userAgent.includes(name)) ??
            'Unknown OS';

        return `${names[browser] ?? browser} on ${platform === 'Mac OS' ? 'macOS' : platform}`;
    }
</script>

<SettingsLayout title="Devices">
    <Section title="Browser sessions" description="Manage and log out your active sessions on other browsers and devices">
        {#if devices.length === 0}
            <p class="text-sm">No sessions are recorded. Session tracking needs SESSION_DRIVER=database.</p>
        {:else}
            <ul class="grid gap-3">
                {#each devices as device, index (index)}
                    <li class="grid gap-0.5 rounded-lg border border-[#19140035] px-4 py-3 text-sm">
                        <span class="font-medium text-[#1b1b18]">{describe(device.userAgent)}</span>
                        <span>
                            {device.ipAddress ?? 'Unknown IP'} ·
                            {#if device.isCurrent}
                                <span class="font-medium text-green-700">This device</span>
                            {:else}
                                Last active {device.lastActive}
                            {/if}
                        </span>
                    </li>
                {/each}
            </ul>
        {/if}
    </Section>

    <Section
        title="Log out other devices"
        description="Enter your password to log out of all your other browser sessions across all of your devices."
    >
        <Form
            action="/settings/devices"
            method="delete"
            options={{ preserveScroll: true }}
            resetOnSuccess
            resetOnError
            class="grid gap-4"
        >
            {#snippet children({ errors, processing })}
                <Field
                    label="Password"
                    name="password"
                    type="password"
                    autocomplete="current-password"
                    required
                    error={errors.password}
                />
                <button
                    type="submit"
                    disabled={processing}
                    class="w-fit rounded-md bg-[#1b1b18] px-4 py-2 text-sm font-medium text-white transition hover:bg-black disabled:opacity-50"
                >
                    Log out other devices
                </button>
            {/snippet}
        </Form>
    </Section>
</SettingsLayout>
