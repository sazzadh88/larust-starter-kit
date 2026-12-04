import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import AppLayout from '@/layouts/AppLayout';

const tabs = [
    { href: '/settings/profile', label: 'Profile' },
    { href: '/settings/password', label: 'Password' },
    { href: '/settings/two-factor', label: 'Two-factor auth' },
    { href: '/settings/devices', label: 'Devices' },
];

export default function SettingsLayout({ title, children }: { title: string; children: ReactNode }) {
    const { url } = usePage();

    return (
        <AppLayout title={title}>
            <div className="grid gap-1">
                <h1 className="text-xl font-medium text-[#1b1b18]">Settings</h1>
                <p className="text-sm">Manage your profile and account settings</p>
            </div>
            <div className="flex flex-col gap-8 md:flex-row">
                <nav className="flex gap-1 md:w-48 md:flex-col">
                    {tabs.map((tab) => (
                        <Link
                            key={tab.href}
                            href={tab.href}
                            aria-current={url.startsWith(tab.href) ? 'page' : undefined}
                            className="rounded-md px-3 py-2 text-sm font-medium text-[#1b1b18] hover:bg-zinc-100 aria-[current=page]:bg-zinc-100"
                        >
                            {tab.label}
                        </Link>
                    ))}
                </nav>
                <div className="grid max-w-xl flex-1 gap-10">{children}</div>
            </div>
        </AppLayout>
    );
}

export function Section({ title, description, children }: { title: string; description: string; children: ReactNode }) {
    return (
        <section className="grid gap-4">
            <div className="grid gap-1">
                <h2 className="font-medium text-[#1b1b18]">{title}</h2>
                <p className="text-sm">{description}</p>
            </div>
            {children}
        </section>
    );
}
