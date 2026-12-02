import { Form } from '@inertiajs/react';

import Button from '../../../components/Button';
import PostFields from '../../../components/PostFields';
import AppLayout from '../../../layouts/AppLayout';

export default function Create({ locales }: { locales: string[] }) {
    return (
        <AppLayout title="New post">
            <Form action="/admin/posts" method="post" className="flex max-w-3xl flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <PostFields locales={locales} errors={errors} />
                        <Button type="submit" disabled={processing} className="self-start">
                            Create post
                        </Button>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
