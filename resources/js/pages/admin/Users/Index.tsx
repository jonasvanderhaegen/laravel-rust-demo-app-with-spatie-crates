import { Form } from '@inertiajs/react';

import Button from '../../../components/Button';
import Pagination from '../../../components/Pagination';
import AppLayout from '../../../layouts/AppLayout';
import type { Paginated } from '../../../types';

interface UserRow {
    id: number;
    name: string;
    email: string;
    roles: string[];
}

interface Props {
    users: Paginated<UserRow>;
    roles: string[];
}

export default function Index({ users, roles }: Props) {
    return (
        <AppLayout title="Users">
            <table className="w-full text-left text-sm">
                <thead className="border-b border-[#19140035] text-[#706f6c]">
                    <tr>
                        <th className="py-2 font-medium">Name</th>
                        <th className="py-2 font-medium">Email</th>
                        <th className="py-2 font-medium">Roles</th>
                    </tr>
                </thead>
                <tbody>
                    {users.data.map((user) => (
                        <tr key={user.id} className="border-b border-[#19140015] align-top">
                            <td className="py-3">{user.name}</td>
                            <td className="py-3 text-[#706f6c]">{user.email}</td>
                            <td className="py-3">
                                <Form
                                    action={`/admin/users/${user.id}/roles`}
                                    method="put"
                                    options={{ preserveScroll: true }}
                                    className="flex flex-wrap items-center gap-3"
                                >
                                    {({ errors, processing }) => (
                                        <>
                                            {roles.map((role) => (
                                                <label key={role} className="flex items-center gap-1.5">
                                                    <input
                                                        type="checkbox"
                                                        name="roles[]"
                                                        value={role}
                                                        defaultChecked={user.roles.includes(role)}
                                                    />
                                                    {role}
                                                </label>
                                            ))}
                                            <Button type="submit" disabled={processing} className="px-3 py-1 text-xs">
                                                Save
                                            </Button>
                                            {errors.roles && (
                                                <span className="text-xs text-red-600">{errors.roles}</span>
                                            )}
                                        </>
                                    )}
                                </Form>
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
            <Pagination links={users.links} />
        </AppLayout>
    );
}
