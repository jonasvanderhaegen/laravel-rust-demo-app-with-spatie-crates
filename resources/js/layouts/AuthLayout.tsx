import { Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface Props {
    title: string;
    children: ReactNode;
}

export default function AuthLayout({ title, children }: Props) {
    return (
        <>
            <Head title={title} />
            <div className="flex min-h-screen items-center justify-center bg-[#FDFDFC] px-6 text-[#706f6c]">
                <main className="flex w-full max-w-sm flex-col gap-6">
                    <Link href="/" className="text-sm font-medium text-[#1b1b18]">
                        &larr; Home
                    </Link>
                    <h1 className="text-2xl font-medium text-[#1b1b18]">{title}</h1>
                    {children}
                </main>
            </div>
        </>
    );
}
