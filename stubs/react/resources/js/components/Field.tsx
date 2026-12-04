import type { InputHTMLAttributes } from 'react';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    name: string;
    error?: string;
}

export default function Field({ label, name, error, ...input }: Props) {
    return (
        <div className="grid gap-1.5">
            <label htmlFor={name} className="text-sm font-medium text-[#1b1b18]">
                {label}
            </label>
            <input
                id={name}
                name={name}
                aria-invalid={error ? true : undefined}
                aria-describedby={error ? `${name}-error` : undefined}
                className="rounded-md border border-[#19140035] px-3 py-2 text-sm text-[#1b1b18] outline-none focus:border-[#1b1b18] read-only:bg-zinc-50 read-only:text-[#706f6c] aria-invalid:border-red-500"
                {...input}
            />
            {error && (
                <p id={`${name}-error`} className="text-sm text-red-600">
                    {error}
                </p>
            )}
        </div>
    );
}

export function SubmitButton({ processing, children }: { processing: boolean; children: string }) {
    return (
        <button
            type="submit"
            disabled={processing}
            className="w-full rounded-md bg-[#1b1b18] px-4 py-2 text-sm font-medium text-white transition hover:bg-black disabled:opacity-50"
        >
            {children}
        </button>
    );
}
