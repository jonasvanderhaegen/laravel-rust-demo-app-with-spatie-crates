import { Link } from '@inertiajs/react';

import { blogUrl } from '../layouts/BlogLayout';

export default function TagList({ tags, locale }: { tags: string[]; locale: string }) {
    if (tags.length === 0) return null;

    return (
        <ul className="flex flex-wrap gap-2 text-xs">
            {tags.map((tag) => (
                <li key={tag}>
                    <Link
                        href={blogUrl('/blog', locale, { tag })}
                        className="rounded-full border border-[#19140035] px-2 py-0.5 hover:bg-black/5"
                    >
                        {tag}
                    </Link>
                </li>
            ))}
        </ul>
    );
}
