<script lang="ts">
    import { Form } from '@inertiajs/svelte';

    import Field from '@/components/Field.svelte';
    import SubmitButton from '@/components/SubmitButton.svelte';
    import AuthLayout from '@/layouts/AuthLayout.svelte';
    import TextLink from '@/layouts/TextLink.svelte';
</script>

<AuthLayout title="Forgot password" description="Enter your email to receive a password reset link">
    <Form action="/forgot-password" method="post" class="grid gap-4">
        {#snippet children({ errors, processing })}
            <Field
                label="Email"
                name="email"
                type="email"
                autocomplete="username"
                required
                autofocus
                error={errors.email}
            />
            <SubmitButton {processing}>Email password reset link</SubmitButton>
        {/snippet}
    </Form>
    <p class="text-center text-sm">
        Or, return to <TextLink href="/login">log in</TextLink>
    </p>
</AuthLayout>
