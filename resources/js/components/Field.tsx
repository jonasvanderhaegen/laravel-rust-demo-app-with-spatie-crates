import type { InputHTMLAttributes } from 'react';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    name: string;
    error?: string;
}

export default function Field({ label, name, error, className = '', ...input }: Props) {
    return (
        <label className="flex flex-col gap-1.5 text-sm">
            <span className="font-medium text-[#1b1b18]">{label}</span>
            <input
                name={name}
                aria-invalid={error ? true : undefined}
                className={`rounded-md border border-[#19140035] px-3 py-2 text-[#1b1b18] outline-none focus:border-[#1b1b18] aria-invalid:border-red-500 ${className}`}
                {...input}
            />
            {error && <span className="text-xs text-red-600">{error}</span>}
        </label>
    );
}
