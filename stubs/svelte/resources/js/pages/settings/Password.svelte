<script lang="ts">
    import { Form } from '@inertiajs/svelte';

    import Field from '@/components/Field.svelte';
    import SubmitButton from '@/components/SubmitButton.svelte';
    import SettingsLayout from '@/layouts/SettingsLayout.svelte';
    import Section from '@/layouts/SettingsSection.svelte';
</script>

<SettingsLayout title="Password settings">
    <Section title="Update password" description="Use a long, random password to keep your account secure">
        <Form
            action="/settings/password"
            method="put"
            options={{ preserveScroll: true }}
            resetOnSuccess
            resetOnError={['password', 'password_confirmation', 'current_password']}
            class="grid gap-4"
        >
            {#snippet children({ errors, processing })}
                <Field
                    label="Current password"
                    name="current_password"
                    type="password"
                    autocomplete="current-password"
                    required
                    error={errors.current_password}
                />
                <Field
                    label="New password"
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
                <div class="w-40">
                    <SubmitButton {processing}>Save password</SubmitButton>
                </div>
            {/snippet}
        </Form>
    </Section>
</SettingsLayout>
