import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface Props {
    title: string;
    description: string;
    children: ReactNode;
}

export default function AuthLayout({ title, description, children }: Props) {
    const { name, status } = usePage().props;

    return (
        <>
            <Head title={title} />
            <div className="flex min-h-screen items-center justify-center bg-[#FDFDFC] px-4 py-12 text-[#706f6c]">
                <main className="w-full max-w-sm">
                    <Link href="/" className="mb-8 block text-center text-sm font-medium text-[#1b1b18]">
                        {name}
                    </Link>
                    <div className="grid gap-6 rounded-lg border border-[#19140035] bg-white p-6 shadow-sm sm:p-8">
                        <div className="grid gap-1 text-center">
                            <h1 className="text-xl font-medium text-[#1b1b18]">{title}</h1>
                            <p className="text-sm">{description}</p>
                        </div>
                        {status && (
                            <p
                                role="status"
                                className="rounded-md bg-green-50 px-3 py-2 text-center text-sm text-green-700"
                            >
                                {status}
                            </p>
                        )}
                        {children}
                    </div>
                </main>
            </div>
        </>
    );
}

export function TextLink({ href, children }: { href: string; children: string }) {
    return (
        <Link href={href} className="font-medium text-[#1b1b18] underline underline-offset-4">
            {children}
        </Link>
    );
}
