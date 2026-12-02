import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { SharedProps } from '../types';

export const DEFAULT_LOCALE = 'en';

/** A blog URL in `locale`, leaving the default locale out of the query string. */
export function blogUrl(path: string, locale: string, query: Record<string, string> = {}): string {
    const params = new URLSearchParams(query);
    if (locale !== DEFAULT_LOCALE) params.set('locale', locale);
    const search = params.toString();
    return search ? `${path}?${search}` : path;
}

interface Props {
    title: string;
    locale: string;
    locales: string[];
    children: ReactNode;
}

export default function BlogLayout({ title, locale, locales, children }: Props) {
    const { name, auth } = usePage<SharedProps>().props;
    const [path, search = ''] = usePage().url.split('?');
    const query = Object.fromEntries(new URLSearchParams(search));
    delete query.locale;

    return (
        <>
            <Head title={title} />
            <div className="min-h-screen bg-[#FDFDFC] text-[#1b1b18]">
                <header className="border-b border-[#19140035]">
                    <nav className="mx-auto flex max-w-3xl items-center gap-6 px-6 py-4 text-sm">
                        <Link href="/" className="font-medium">
                            {name}
                        </Link>
                        <Link href={blogUrl('/blog', locale)} className="text-[#706f6c] hover:text-[#1b1b18]">
                            Blog
                        </Link>
                        <div className="ml-auto flex items-center gap-2" aria-label="Language">
                            {locales.map((option) => (
                                <Link
                                    key={option}
                                    href={blogUrl(path, option, query)}
                                    className={`uppercase ${option === locale ? 'font-medium' : 'text-[#706f6c] hover:text-[#1b1b18]'}`}
                                >
                                    {option}
                                </Link>
                            ))}
                        </div>
                        <Link
                            href={auth.user ? '/dashboard' : '/login'}
                            className="text-[#706f6c] hover:text-[#1b1b18]"
                        >
                            {auth.user ? 'Dashboard' : 'Log in'}
                        </Link>
                    </nav>
                </header>
                <main className="mx-auto flex max-w-3xl flex-col gap-8 px-6 py-10">{children}</main>
            </div>
        </>
    );
}
