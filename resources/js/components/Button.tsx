import type { ButtonHTMLAttributes } from 'react';

export default function Button({ className = '', ...button }: ButtonHTMLAttributes<HTMLButtonElement>) {
    return (
        <button
            className={`inline-flex items-center justify-center rounded-md bg-[#1b1b18] px-4 py-2 text-sm font-medium text-white transition hover:bg-black disabled:opacity-50 ${className}`}
            {...button}
        />
    );
}
