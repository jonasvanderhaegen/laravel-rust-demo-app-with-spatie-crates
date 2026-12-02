import { Form, Link, usePage } from '@inertiajs/react';

import Button from '../../components/Button';
import Field from '../../components/Field';
import AppLayout from '../../layouts/AppLayout';
import type { SharedProps } from '../../types';

interface Props {
    name: string;
    email: string;
}

export default function Profile({ name, email }: Props) {
    const avatar = usePage<SharedProps>().props.auth.user?.avatar ?? null;

    return (
        <AppLayout title="Profile">
            <section className="flex max-w-md flex-col gap-3">
                <h2 className="font-medium">Avatar</h2>
                <div className="flex items-center gap-4">
                    {avatar ? (
                        <img src={avatar} alt="Your avatar" className="size-16 rounded-full" />
                    ) : (
                        <div className="size-16 rounded-full bg-black/5" aria-hidden />
                    )}
                    {avatar && (
                        <Link
                            href="/settings/avatar"
                            method="delete"
                            as="button"
                            preserveScroll
                            className="text-sm underline"
                        >
                            Remove
                        </Link>
                    )}
                </div>
                <Form
                    action="/settings/avatar"
                    method="post"
                    resetOnSuccess
                    options={{ preserveScroll: true }}
                    className="flex flex-col gap-2"
                >
                    {({ errors, processing }) => (
                        <>
                            <input
                                type="file"
                                name="avatar"
                                accept="image/jpeg,image/png,image/webp"
                                required
                                className="text-sm"
                            />
                            {errors.avatar && <p className="text-sm text-red-600">{errors.avatar}</p>}
                            <div>
                                <Button type="submit" disabled={processing}>
                                    Upload avatar
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </section>
            <Form
                action="/settings/profile"
                method="put"
                options={{ preserveScroll: true }}
                className="flex max-w-md flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Name"
                            name="name"
                            autoComplete="name"
                            defaultValue={name}
                            required
                            error={errors.name}
                        />
                        <Field
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="email"
                            defaultValue={email}
                            required
                            error={errors.email}
                        />
                        <div className="flex items-center gap-4">
                            <Button type="submit" disabled={processing}>
                                Save
                            </Button>
                            <Link href="/settings/password" className="text-sm underline">
                                Change password
                            </Link>
                        </div>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
