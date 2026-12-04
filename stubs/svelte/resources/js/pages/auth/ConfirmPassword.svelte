<script lang="ts">
    import { Form } from '@inertiajs/svelte';

    import Field from '@/components/Field.svelte';
    import SubmitButton from '@/components/SubmitButton.svelte';
    import AuthLayout from '@/layouts/AuthLayout.svelte';
</script>

<AuthLayout
    title="Confirm your password"
    description="This is a secure area of the application. Please confirm your password before continuing."
>
    <Form action="/confirm-password" method="post" resetOnSuccess={['password']} class="grid gap-4">
        {#snippet children({ errors, processing })}
            <Field
                label="Password"
                name="password"
                type="password"
                autocomplete="current-password"
                required
                autofocus
                error={errors.password}
            />
            <SubmitButton {processing}>Confirm password</SubmitButton>
        {/snippet}
    </Form>
</AuthLayout>
