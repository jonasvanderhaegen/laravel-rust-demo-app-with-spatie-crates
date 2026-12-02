import { Form } from '@inertiajs/react';

import Button from '../../components/Button';
import Field from '../../components/Field';
import AppLayout from '../../layouts/AppLayout';

export default function Password() {
    return (
        <AppLayout title="Password">
            <Form
                action="/settings/password"
                method="put"
                resetOnError
                resetOnSuccess
                options={{ preserveScroll: true }}
                className="flex max-w-md flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Current password"
                            name="current_password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.current_password}
                        />
                        <Field
                            label="New password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password}
                        />
                        <Field
                            label="Confirm new password"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                        />
                        <Button type="submit" disabled={processing} className="self-start">
                            Update password
                        </Button>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
