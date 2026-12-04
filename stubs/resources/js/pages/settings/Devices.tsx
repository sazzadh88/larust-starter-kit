import { Form } from '@inertiajs/react';

import Field from '@/components/Field';
import SettingsLayout, { Section } from '@/layouts/SettingsLayout';

interface Device {
    ipAddress: string | null;
    userAgent: string | null;
    lastActive: string;
    isCurrent: boolean;
}

export default function Devices({ devices }: { devices: Device[] }) {
    return (
        <SettingsLayout title="Devices">
            <Section
                title="Browser sessions"
                description="Manage and log out your active sessions on other browsers and devices"
            >
                {devices.length === 0 ? (
                    <p className="text-sm">No sessions are recorded. Session tracking needs SESSION_DRIVER=database.</p>
                ) : (
                    <ul className="grid gap-3">
                        {devices.map((device, index) => (
                            <li
                                key={index}
                                className="grid gap-0.5 rounded-lg border border-[#19140035] px-4 py-3 text-sm"
                            >
                                <span className="font-medium text-[#1b1b18]">{describe(device.userAgent)}</span>
                                <span>
                                    {device.ipAddress ?? 'Unknown IP'} ·{' '}
                                    {device.isCurrent ? (
                                        <span className="font-medium text-green-700">This device</span>
                                    ) : (
                                        `Last active ${device.lastActive}`
                                    )}
                                </span>
                            </li>
                        ))}
                    </ul>
                )}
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
                    className="grid gap-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field
                                label="Password"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                required
                                error={errors.password}
                            />
                            <button
                                type="submit"
                                disabled={processing}
                                className="w-fit rounded-md bg-[#1b1b18] px-4 py-2 text-sm font-medium text-white transition hover:bg-black disabled:opacity-50"
                            >
                                Log out other devices
                            </button>
                        </>
                    )}
                </Form>
            </Section>
        </SettingsLayout>
    );
}

function describe(userAgent: string | null) {
    if (!userAgent) return 'Unknown device';

    const browser = ['Edg', 'OPR', 'Firefox', 'Chrome', 'Safari'].find((name) => userAgent.includes(name)) ?? 'Browser';
    const platform =
        ['Windows', 'Android', 'iPhone', 'iPad', 'Mac OS', 'Linux'].find((name) => userAgent.includes(name)) ??
        'Unknown OS';

    return `${{ Edg: 'Edge', OPR: 'Opera' }[browser] ?? browser} on ${platform === 'Mac OS' ? 'macOS' : platform}`;
}
