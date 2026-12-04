<script lang="ts">
    import { Form } from '@inertiajs/svelte';

    import Field from '@/components/Field.svelte';
    import SubmitButton from '@/components/SubmitButton.svelte';
    import AuthLayout from '@/layouts/AuthLayout.svelte';
    import TextLink from '@/layouts/TextLink.svelte';
</script>

<AuthLayout title="Create an account" description="Enter your details below to create your account">
    <Form
        action="/register"
        method="post"
        resetOnSuccess={['password', 'password_confirmation']}
        class="grid gap-4"
    >
        {#snippet children({ errors, processing })}
            <Field label="Name" name="name" autocomplete="name" required autofocus error={errors.name} />
            <Field label="Email" name="email" type="email" autocomplete="email" required error={errors.email} />
            <Field
                label="Password"
                name="password"
                type="password"
                autocomplete="new-password"
                required
                error={errors.password}
            />
            <Field
                label="Confirm password"
                name="password_confirmation"
                type="password"
                autocomplete="new-password"
                required
                error={errors.password_confirmation}
            />
            <SubmitButton {processing}>Create account</SubmitButton>
        {/snippet}
    </Form>
    <p class="text-center text-sm">
        Already have an account? <TextLink href="/login">Log in</TextLink>
    </p>
</AuthLayout>
