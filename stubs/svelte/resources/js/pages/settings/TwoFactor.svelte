<script lang="ts">
    import { Form } from '@inertiajs/svelte';

    import Field from '@/components/Field.svelte';
    import SubmitButton from '@/components/SubmitButton.svelte';
    import SettingsLayout from '@/layouts/SettingsLayout.svelte';
    import Section from '@/layouts/SettingsSection.svelte';

    interface Props {
        enabled: boolean;
        qrCodeSvg: string | null;
        setupKey: string | null;
        recoveryCodes: string[] | null;
    }

    let { enabled, qrCodeSvg, setupKey, recoveryCodes }: Props = $props();

    const secondaryButton =
        'w-fit rounded-md border border-[#19140035] px-4 py-2 text-sm font-medium text-[#1b1b18] transition hover:border-[#1915014a] disabled:opacity-50';
</script>

<SettingsLayout title="Two-factor authentication">
    <Section
        title="Two-factor authentication"
        description="Add additional security to your account with a code from an authenticator app when you log in"
    >
        {#if enabled}
            <p class="w-fit rounded-md bg-green-50 px-3 py-1 text-sm font-medium text-green-700">Enabled</p>
        {/if}

        {#if !enabled && !setupKey}
            <Form action="/settings/two-factor" method="post" options={{ preserveScroll: true }}>
                {#snippet children({ processing })}
                    <div class="w-48">
                        <SubmitButton {processing}>Enable 2FA</SubmitButton>
                    </div>
                {/snippet}
            </Form>
        {/if}

        {#if !enabled && setupKey}
            <div class="grid gap-4">
                <p class="text-sm">
                    Scan this QR code with your authenticator app, or enter the setup key, then enter the 6-digit code it
                    shows.
                </p>
                {#if qrCodeSvg}
                    <div class="w-fit rounded-lg border border-[#19140035] bg-white p-3">
                        {@html qrCodeSvg}
                    </div>
                {/if}
                <p class="text-sm">
                    Setup key: <code class="rounded bg-zinc-100 px-1.5 py-0.5 font-mono text-[#1b1b18]">{setupKey}</code>
                </p>
                <Form
                    action="/settings/two-factor/confirmation"
                    method="post"
                    options={{ preserveScroll: true }}
                    resetOnError
                    class="grid gap-4"
                >
                    {#snippet children({ errors, processing })}
                        <Field
                            label="Code"
                            name="code"
                            inputmode="numeric"
                            autocomplete="one-time-code"
                            maxlength={6}
                            required
                            error={errors.code}
                        />
                        <div class="w-40">
                            <SubmitButton {processing}>Confirm</SubmitButton>
                        </div>
                    {/snippet}
                </Form>
            </div>
        {/if}

        {#if enabled}
            <Form action="/settings/two-factor" method="delete" options={{ preserveScroll: true }}>
                {#snippet children({ processing })}
                    <button
                        type="submit"
                        disabled={processing}
                        class="w-fit rounded-md bg-red-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-700 disabled:opacity-50"
                    >
                        Disable 2FA
                    </button>
                {/snippet}
            </Form>
        {/if}
    </Section>

    {#if recoveryCodes}
        <Section
            title="Recovery codes"
            description="Store these codes in a secure password manager. Each one can be used once to log in if you lose your authenticator device."
        >
            <ul class="grid gap-1 rounded-lg bg-zinc-100 p-4 font-mono text-sm text-[#1b1b18] sm:grid-cols-2">
                {#each recoveryCodes as code (code)}
                    <li>{code}</li>
                {/each}
            </ul>
            <Form action="/settings/two-factor/recovery-codes" method="post" options={{ preserveScroll: true }}>
                {#snippet children({ processing })}
                    <button type="submit" disabled={processing} class={secondaryButton}>
                        Regenerate recovery codes
                    </button>
                {/snippet}
            </Form>
        </Section>
    {/if}
</SettingsLayout>
