import BlogLayout from '../../layouts/BlogLayout';
import type { PostSummary } from '../../types/blog';
import { TagList } from './Index';

interface Props {
    post: PostSummary & { html: string };
    locale: string;
    locales: string[];
}

export default function Show({ post, locale, locales }: Props) {
    return (
        <BlogLayout title={post.title} locale={locale} locales={locales}>
            <header className="flex flex-col gap-3">
                <h1 className="text-3xl font-medium">{post.title}</h1>
                {post.published_at && (
                    <time dateTime={post.published_at} className="text-sm text-[#706f6c]">
                        {new Date(post.published_at).toLocaleDateString(locale)}
                    </time>
                )}
                <TagList tags={post.tags} locale={locale} />
            </header>
            {post.cover && (
                <picture>
                    <source srcSet={post.cover.webp} type="image/webp" />
                    <img src={post.cover.url} alt="" className="w-full rounded-md" />
                </picture>
            )}
            {/* Rendered server-side by spatie-laravel-markdown, which escapes raw HTML in the source. */}
            <article className="markdown" dangerouslySetInnerHTML={{ __html: post.html }} />
        </BlogLayout>
    );
}
