import Pagination from '../../../components/Pagination';
import AppLayout from '../../../layouts/AppLayout';
import type { Paginated } from '../../../types';

interface ActivityRow {
    id: number;
    log_name: string | null;
    event: string | null;
    description: string;
    causer: string | null;
    subject: string | null;
    changes: Record<string, unknown>;
    properties: Record<string, unknown>;
    created_at: string;
}

interface Props {
    activities: Paginated<ActivityRow>;
}

function details(activity: ActivityRow): string {
    const data = { ...activity.changes, ...activity.properties };

    return Object.keys(data).length ? JSON.stringify(data) : '';
}

export default function Index({ activities }: Props) {
    return (
        <AppLayout title="Activity">
            {activities.data.length === 0 ? (
                <p className="text-sm text-[#706f6c]">No activity recorded yet.</p>
            ) : (
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-[#19140035] text-[#706f6c]">
                        <tr>
                            <th className="py-2 font-medium">When</th>
                            <th className="py-2 font-medium">Log</th>
                            <th className="py-2 font-medium">By</th>
                            <th className="py-2 font-medium">Activity</th>
                            <th className="py-2 font-medium">Details</th>
                        </tr>
                    </thead>
                    <tbody>
                        {activities.data.map((activity) => (
                            <tr key={activity.id} className="border-b border-[#19140015] align-top">
                                <td className="py-3 whitespace-nowrap text-[#706f6c]">
                                    {new Date(activity.created_at).toLocaleString()}
                                </td>
                                <td className="py-3">{activity.log_name ?? 'default'}</td>
                                <td className="py-3">{activity.causer ?? 'System'}</td>
                                <td className="py-3">
                                    {activity.description}
                                    {activity.subject && (
                                        <span className="block text-xs text-[#706f6c]">{activity.subject}</span>
                                    )}
                                </td>
                                <td className="py-3 font-mono text-xs break-all text-[#706f6c]">{details(activity)}</td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            )}
            <Pagination links={activities.links} />
        </AppLayout>
    );
}
