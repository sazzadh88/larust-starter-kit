<script lang="ts">
    import { Form, page } from '@inertiajs/svelte';

    import Field from '@/components/Field.svelte';
    import SubmitButton from '@/components/SubmitButton.svelte';
    import SettingsLayout from '@/layouts/SettingsLayout.svelte';
    import Section from '@/layouts/SettingsSection.svelte';

    const user = $derived(page.props.auth.user);
</script>

<SettingsLayout title="Profile settings">
    <Section title="Profile information" description="Update your name and email address">
        <Form action="/settings/profile" method="patch" options={{ preserveScroll: true }} class="grid gap-4">
            {#snippet children({ errors, processing })}
                <Field label="Name" name="name" value={user?.name} autocomplete="name" required error={errors.name} />
                <Field
                    label="Email"
                    name="email"
                    type="email"
                    value={user?.email}
                    autocomplete="username"
                    required
                    error={errors.email}
                />
                <div class="w-32">
                    <SubmitButton {processing}>Save</SubmitButton>
                </div>
            {/snippet}
        </Form>
    </Section>

    <Section title="Delete account" description="Delete your account and all of its resources. This cannot be undone.">
        <Form
            action="/settings/profile"
            method="delete"
            options={{ preserveScroll: true }}
            resetOnError
            class="grid gap-4 rounded-lg border border-red-200 bg-red-50 p-4"
        >
            {#snippet children({ errors, processing })}
                <Field
                    label="Confirm with your password"
                    name="password"
                    type="password"
                    autocomplete="current-password"
                    required
                    error={errors.password}
                />
                <button
                    type="submit"
                    disabled={processing}
                    class="w-fit rounded-md bg-red-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-700 disabled:opacity-50"
                >
                    Delete account
                </button>
            {/snippet}
        </Form>
    </Section>
</SettingsLayout>
