import { Form, Link } from '@inertiajs/react';

import Button from '../../components/Button';
import Field from '../../components/Field';
import AppLayout from '../../layouts/AppLayout';

interface Props {
    name: string;
    email: string;
}

export default function Profile({ name, email }: Props) {
    return (
        <AppLayout title="Profile">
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
