import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { SharedProps } from '../types';

interface Props {
    title: string;
    children: ReactNode;
}

export default function AppLayout({ title, children }: Props) {
    const { name, status, auth } = usePage<SharedProps>().props;

    return (
        <>
            <Head title={title} />
            <div className="min-h-screen bg-[#FDFDFC] text-[#1b1b18]">
                <header className="border-b border-[#19140035]">
                    <nav className="mx-auto flex max-w-5xl items-center gap-6 px-6 py-4 text-sm">
                        <Link href="/" className="font-medium">
                            {name}
                        </Link>
                        <Link href="/dashboard" className="text-[#706f6c] hover:text-[#1b1b18]">
                            Dashboard
                        </Link>
                        <Link href="/blog" className="text-[#706f6c] hover:text-[#1b1b18]">
                            Blog
                        </Link>
                        {auth.user?.permissions.includes('create posts') && (
                            <Link href="/admin/posts" className="text-[#706f6c] hover:text-[#1b1b18]">
                                Posts
                            </Link>
                        )}
                        {auth.user?.permissions.includes('manage users') && (
                            <Link href="/admin/users" className="text-[#706f6c] hover:text-[#1b1b18]">
                                Users
                            </Link>
                        )}
                        {auth.user?.permissions.includes('view activity') && (
                            <Link href="/admin/activity" className="text-[#706f6c] hover:text-[#1b1b18]">
                                Activity
                            </Link>
                        )}
                        <div className="ml-auto flex items-center gap-4">
                            {auth.user && (
                                <Link
                                    href="/settings/profile"
                                    className="flex items-center gap-2 text-[#706f6c] hover:text-[#1b1b18]"
                                >
                                    {auth.user.avatar && (
                                        <img src={auth.user.avatar} alt="" className="size-6 rounded-full" />
                                    )}
                                    {auth.user.name}
                                </Link>
                            )}
                            <Link
                                href="/logout"
                                method="post"
                                as="button"
                                className="text-[#706f6c] hover:text-[#1b1b18]"
                            >
                                Log out
                            </Link>
                        </div>
                    </nav>
                </header>
                <main className="mx-auto flex max-w-5xl flex-col gap-6 px-6 py-10">
                    {status && <p className="rounded-md bg-green-50 px-4 py-2 text-sm text-green-800">{status}</p>}
                    <h1 className="text-2xl font-medium">{title}</h1>
                    {children}
                </main>
            </div>
        </>
    );
}
