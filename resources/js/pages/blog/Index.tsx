import { Link } from '@inertiajs/react';

import Pagination from '../../components/Pagination';
import BlogLayout, { blogUrl } from '../../layouts/BlogLayout';
import type { Paginated } from '../../types';
import type { PostSummary } from '../../types/blog';

interface Props {
    posts: Paginated<PostSummary>;
    tag: string | null;
    locale: string;
    locales: string[];
}

export default function Index({ posts, tag, locale, locales }: Props) {
    return (
        <BlogLayout title={tag ? `Posts tagged ${tag}` : 'Blog'} locale={locale} locales={locales}>
            <div className="flex items-baseline justify-between">
                <h1 className="text-2xl font-medium">{tag ? `Tagged “${tag}”` : 'Blog'}</h1>
                {tag && (
                    <Link href={blogUrl('/blog', locale)} className="text-sm underline">
                        All posts
                    </Link>
                )}
            </div>

            {posts.data.length === 0 ? (
                <p className="text-[#706f6c]">Nothing published yet.</p>
            ) : (
                <ul className="flex flex-col gap-10">
                    {posts.data.map((post) => (
                        <li key={post.slug} className="flex flex-col gap-3">
                            {post.cover && (
                                <Link href={blogUrl(`/blog/${post.slug}`, locale)}>
                                    <img src={post.cover.thumb} alt="" className="w-full max-w-xs rounded-md" />
                                </Link>
                            )}
                            <Link
                                href={blogUrl(`/blog/${post.slug}`, locale)}
                                className="text-xl font-medium hover:underline"
                            >
                                {post.title}
                            </Link>
                            {post.published_at && (
                                <time dateTime={post.published_at} className="text-sm text-[#706f6c]">
                                    {new Date(post.published_at).toLocaleDateString(locale)}
                                </time>
                            )}
                            {post.excerpt && <p>{post.excerpt}</p>}
                            <TagList tags={post.tags} locale={locale} />
                        </li>
                    ))}
                </ul>
            )}
            <Pagination links={posts.links} />
        </BlogLayout>
    );
}

export function TagList({ tags, locale }: { tags: string[]; locale: string }) {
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
