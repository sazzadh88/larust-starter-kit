<script lang="ts">
    import { Form } from '@inertiajs/svelte';

    import Field from '@/components/Field.svelte';
    import SubmitButton from '@/components/SubmitButton.svelte';
    import AuthLayout from '@/layouts/AuthLayout.svelte';

    let usingRecoveryCode = $state(false);
</script>

<AuthLayout
    title={usingRecoveryCode ? 'Recovery code' : 'Authentication code'}
    description={usingRecoveryCode
        ? 'Please confirm access to your account by entering one of your emergency recovery codes.'
        : 'Enter the authentication code provided by your authenticator application.'}
>
    <Form action="/two-factor-challenge" method="post" resetOnError class="grid gap-4">
        {#snippet children({ errors, processing })}
            {#if usingRecoveryCode}
                <Field
                    label="Recovery code"
                    name="recovery_code"
                    autocomplete="one-time-code"
                    required
                    autofocus
                    error={errors.recovery_code}
                />
            {:else}
                <Field
                    label="Code"
                    name="code"
                    inputmode="numeric"
                    autocomplete="one-time-code"
                    maxlength={6}
                    required
                    autofocus
                    error={errors.code}
                />
            {/if}
            <SubmitButton {processing}>Continue</SubmitButton>
        {/snippet}
    </Form>
    <button
        type="button"
        onclick={() => (usingRecoveryCode = !usingRecoveryCode)}
        class="text-center text-sm font-medium text-[#1b1b18] underline underline-offset-4"
    >
        {usingRecoveryCode ? 'Use an authentication code' : 'Use a recovery code'}
    </button>
</AuthLayout>
