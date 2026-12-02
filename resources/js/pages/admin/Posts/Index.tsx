import { Form, Link } from '@inertiajs/react';

import Button from '../../../components/Button';
import Pagination from '../../../components/Pagination';
import AppLayout from '../../../layouts/AppLayout';
import type { Paginated } from '../../../types';

interface PostRow {
    id: number;
    slug: string;
    title: string;
    author: string;
    status: 'draft' | 'scheduled' | 'published';
    published_at: string | null;
    updated_at: string;
    can_update: boolean;
    can_delete: boolean;
}

interface Props {
    posts: Paginated<PostRow>;
    can_create: boolean;
}

function currentFilter(name: string): string {
    return new URLSearchParams(window.location.search).get(`filter[${name}]`) ?? '';
}

export default function Index({ posts, can_create }: Props) {
    return (
        <AppLayout title="Posts">
            <div className="flex flex-wrap items-end justify-between gap-4">
                <Form
                    action="/admin/posts"
                    method="get"
                    transform={(data) => Object.fromEntries(Object.entries(data).filter(([, value]) => value !== ''))}
                    className="flex flex-wrap items-end gap-3 text-sm"
                >
                    <input
                        name="filter[search]"
                        placeholder="Search titles"
                        defaultValue={currentFilter('search')}
                        className="rounded-md border border-[#19140035] px-3 py-2"
                    />
                    <select
                        name="filter[status]"
                        defaultValue={currentFilter('status')}
                        className="rounded-md border border-[#19140035] px-3 py-2"
                    >
                        <option value="">Any status</option>
                        <option value="draft">Draft</option>
                        <option value="scheduled">Scheduled</option>
                        <option value="published">Published</option>
                    </select>
                    <input
                        name="filter[tag]"
                        placeholder="Tag"
                        defaultValue={currentFilter('tag')}
                        className="rounded-md border border-[#19140035] px-3 py-2"
                    />
                    <Button type="submit">Filter</Button>
                </Form>
                {can_create && (
                    <Link href="/admin/posts/create" className="text-sm font-medium underline">
                        New post
                    </Link>
                )}
            </div>

            {posts.data.length === 0 ? (
                <p className="text-sm text-[#706f6c]">No posts found.</p>
            ) : (
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-[#19140035] text-[#706f6c]">
                        <tr>
                            <th className="py-2 font-medium">Title</th>
                            <th className="py-2 font-medium">Author</th>
                            <th className="py-2 font-medium">Status</th>
                            <th className="py-2 font-medium">Updated</th>
                            <th className="py-2" />
                        </tr>
                    </thead>
                    <tbody>
                        {posts.data.map((post) => (
                            <tr key={post.id} className="border-b border-[#19140015]">
                                <td className="py-3">
                                    {post.title}
                                    <span className="block text-xs text-[#706f6c]">/{post.slug}</span>
                                </td>
                                <td className="py-3">{post.author}</td>
                                <td className="py-3 capitalize">{post.status}</td>
                                <td className="py-3 text-[#706f6c]">
                                    {new Date(post.updated_at).toLocaleDateString()}
                                </td>
                                <td className="py-3 text-right">
                                    {post.can_update && (
                                        <Link href={`/admin/posts/${post.id}/edit`} className="underline">
                                            Edit
                                        </Link>
                                    )}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            )}
            <Pagination links={posts.links} />
        </AppLayout>
    );
}
