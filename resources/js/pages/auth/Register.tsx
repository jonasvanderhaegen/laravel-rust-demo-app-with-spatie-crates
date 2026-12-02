import { Form, Link } from '@inertiajs/react';

import Button from '../../components/Button';
import Field from '../../components/Field';
import AuthLayout from '../../layouts/AuthLayout';

export default function Register() {
    return (
        <AuthLayout title="Create an account">
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="Name" name="name" autoComplete="name" required autoFocus error={errors.name} />
                        <Field
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="email"
                            required
                            error={errors.email}
                        />
                        <Field
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password}
                        />
                        <Field
                            label="Confirm password"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                        />
                        <Button type="submit" disabled={processing}>
                            Register
                        </Button>
                        <p className="text-sm">
                            Already registered?{' '}
                            <Link href="/login" className="font-medium text-[#1b1b18] underline">
                                Log in
                            </Link>
                        </p>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
