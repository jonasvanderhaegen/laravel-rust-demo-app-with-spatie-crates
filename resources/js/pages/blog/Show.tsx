import PublishedDate from '../../components/PublishedDate';
import TagList from '../../components/TagList';
import BlogLayout from '../../layouts/BlogLayout';
import type { PostSummary } from '../../types/blog';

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
                <PublishedDate at={post.published_at} locale={locale} />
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
