import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface Props {
    title: string;
    children: ReactNode;
}

export default function AppLayout({ title, children }: Props) {
    const { name, auth, status } = usePage().props;

    return (
        <>
            <Head title={title} />
            <div className="min-h-screen bg-[#FDFDFC] text-[#706f6c]">
                <header className="flex items-center justify-between border-b border-[#19140035] bg-white px-6 py-4">
                    <nav className="flex items-center gap-6 text-sm font-medium text-[#1b1b18]">
                        <Link href="/">{name}</Link>
                        <Link href="/dashboard">Dashboard</Link>
                        <Link href="/settings/profile">Settings</Link>
                    </nav>
                    <div className="flex items-center gap-4 text-sm">
                        <span>{auth.user?.name}</span>
                        <Link
                            href="/logout"
                            method="post"
                            as="button"
                            className="font-medium text-[#1b1b18] underline underline-offset-4"
                        >
                            Log out
                        </Link>
                    </div>
                </header>
                <main className="mx-auto grid max-w-5xl gap-6 px-6 py-10">
                    {status && (
                        <p role="status" className="rounded-md bg-green-50 px-3 py-2 text-sm text-green-700">
                            {status}
                        </p>
                    )}
                    {children}
                </main>
            </div>
        </>
    );
}
