import { Form, Link } from '@inertiajs/react';

import Button from '../../../components/Button';
import PostFields, { type PostContent } from '../../../components/PostFields';
import AppLayout from '../../../layouts/AppLayout';

type Status = 'draft' | 'scheduled' | 'published';

interface Cover {
    url: string;
    thumb: string;
    webp: string;
}

interface Props {
    post: PostContent & { id: number; status: Status; published_at: string | null };
    locales: string[];
    can_publish: boolean;
    can_delete: boolean;
    cover: Cover | null;
}

export default function Edit({ post, locales, can_publish, can_delete, cover }: Props) {
    return (
        <AppLayout title="Edit post">
            <div className="flex max-w-3xl flex-col gap-8">
                <Form
                    action={`/admin/posts/${post.id}`}
                    method="put"
                    options={{ preserveScroll: true }}
                    className="flex flex-col gap-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <PostFields locales={locales} post={post} errors={errors} />
                            <Button type="submit" disabled={processing} className="self-start">
                                Save
                            </Button>
                        </>
                    )}
                </Form>

                <section className="flex flex-col gap-3 rounded-md border border-[#19140035] p-4 text-sm">
                    <h2 className="font-medium">Cover image</h2>
                    {cover ? (
                        <img src={cover.thumb} alt="" className="w-80 rounded-md border border-[#19140015]" />
                    ) : (
                        <p className="text-[#706f6c]">No cover image yet.</p>
                    )}
                    <div className="flex flex-wrap items-end gap-3">
                        <Form
                            action={`/admin/posts/${post.id}/cover`}
                            method="post"
                            resetOnSuccess
                            options={{ preserveScroll: true }}
                            className="flex flex-wrap items-end gap-3"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <label className="flex flex-col gap-1.5">
                                        <span>JPEG, PNG or WebP, up to 10 MB</span>
                                        <input type="file" name="cover" accept="image/jpeg,image/png,image/webp" />
                                        {errors.cover && <span className="text-xs text-red-600">{errors.cover}</span>}
                                    </label>
                                    <Button type="submit" disabled={processing}>
                                        Upload
                                    </Button>
                                </>
                            )}
                        </Form>
                        {cover && (
                            <Link
                                href={`/admin/posts/${post.id}/cover`}
                                method="delete"
                                as="button"
                                preserveScroll
                                className="rounded-md px-4 py-2 hover:bg-black/5"
                            >
                                Remove
                            </Link>
                        )}
                    </div>
                </section>

                <section className="flex flex-col gap-3 rounded-md border border-[#19140035] p-4 text-sm">
                    <h2 className="font-medium">Publication</h2>
                    <p className="text-[#706f6c]">
                        {post.status === 'draft' && 'This post is a draft.'}
                        {post.status !== 'draft' &&
                            `${post.status === 'scheduled' ? 'Scheduled for' : 'Published'} ${new Date(post.published_at!).toLocaleString()}.`}
                    </p>
                    {can_publish && (
                        <div className="flex flex-wrap items-end gap-3">
                            <Form
                                action={`/admin/posts/${post.id}/publication`}
                                method="put"
                                transform={(data) => ({
                                    publish_at: data.publish_at
                                        ? new Date(String(data.publish_at)).toISOString()
                                        : null,
                                })}
                                options={{ preserveScroll: true }}
                                className="flex items-end gap-3"
                            >
                                {({ processing }) => (
                                    <>
                                        <label className="flex flex-col gap-1.5">
                                            <span>Publish at (optional)</span>
                                            <input
                                                type="datetime-local"
                                                name="publish_at"
                                                className="rounded-md border border-[#19140035] px-3 py-2"
                                            />
                                        </label>
                                        <Button type="submit" disabled={processing}>
                                            Publish
                                        </Button>
                                    </>
                                )}
                            </Form>
                            {post.status !== 'draft' && (
                                <Link
                                    href={`/admin/posts/${post.id}/publication`}
                                    method="delete"
                                    as="button"
                                    preserveScroll
                                    className="rounded-md px-4 py-2 hover:bg-black/5"
                                >
                                    Unpublish
                                </Link>
                            )}
                        </div>
                    )}
                </section>

                {can_delete && (
                    <Link
                        href={`/admin/posts/${post.id}`}
                        method="delete"
                        as="button"
                        className="self-start text-sm text-red-600 hover:underline"
                    >
                        Delete post
                    </Link>
                )}
            </div>
        </AppLayout>
    );
}
