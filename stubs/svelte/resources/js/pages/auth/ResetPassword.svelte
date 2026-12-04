<script lang="ts">
    import { Form } from '@inertiajs/svelte';

    import Field from '@/components/Field.svelte';
    import SubmitButton from '@/components/SubmitButton.svelte';
    import AuthLayout from '@/layouts/AuthLayout.svelte';

    interface Props {
        token: string;
        email: string;
    }

    let { token, email }: Props = $props();
</script>

<AuthLayout title="Reset password" description="Please enter your new password below">
    <Form
        action="/reset-password"
        method="post"
        resetOnSuccess={['password', 'password_confirmation']}
        class="grid gap-4"
    >
        {#snippet children({ errors, processing })}
            <input type="hidden" name="token" value={token} />
            <Field
                label="Email"
                name="email"
                type="email"
                autocomplete="username"
                value={email}
                readonly
                error={errors.email}
            />
            <Field
                label="Password"
                name="password"
                type="password"
                autocomplete="new-password"
                required
                autofocus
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
            <SubmitButton {processing}>Reset password</SubmitButton>
        {/snippet}
    </Form>
</AuthLayout>
