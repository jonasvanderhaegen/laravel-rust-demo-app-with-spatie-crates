import { Form, Link } from '@inertiajs/react';

import Button from '../../components/Button';
import Field from '../../components/Field';
import AuthLayout from '../../layouts/AuthLayout';

export default function Login() {
    return (
        <AuthLayout title="Log in">
            <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="email"
                            required
                            autoFocus
                            error={errors.email}
                        />
                        <Field
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />
                        <label className="flex items-center gap-2 text-sm">
                            <input type="checkbox" name="remember" value="true" />
                            Remember me
                        </label>
                        <Button type="submit" disabled={processing}>
                            Log in
                        </Button>
                        <p className="text-sm">
                            No account yet?{' '}
                            <Link href="/register" className="font-medium text-[#1b1b18] underline">
                                Register
                            </Link>
                        </p>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
