<script lang="ts">
    import { Form } from '@inertiajs/svelte';

    import Field from '@/components/Field.svelte';
    import SubmitButton from '@/components/SubmitButton.svelte';
    import AuthLayout from '@/layouts/AuthLayout.svelte';
    import TextLink from '@/layouts/TextLink.svelte';
</script>

<AuthLayout title="Log in to your account" description="Enter your email and password below to log in">
    <Form action="/login" method="post" resetOnSuccess={['password']} class="grid gap-4">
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
            <Field
                label="Password"
                name="password"
                type="password"
                autocomplete="current-password"
                required
                error={errors.password}
            />
            <div class="flex items-center justify-between text-sm">
                <label class="flex items-center gap-2">
                    <input type="checkbox" name="remember" value="true" />
                    Remember me
                </label>
                <TextLink href="/forgot-password">Forgot password?</TextLink>
            </div>
            <SubmitButton {processing}>Log in</SubmitButton>
        {/snippet}
    </Form>
    <p class="text-center text-sm">
        Don't have an account? <TextLink href="/register">Sign up</TextLink>
    </p>
</AuthLayout>
