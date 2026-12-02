import AppLayout from '../layouts/AppLayout';

interface Props {
    name: string;
}

export default function Dashboard({ name }: Props) {
    return (
        <AppLayout title="Dashboard">
            <p className="text-[#706f6c]">Welcome back, {name}.</p>
        </AppLayout>
    );
}
