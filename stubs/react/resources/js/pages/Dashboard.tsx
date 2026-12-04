import AppLayout from '@/layouts/AppLayout';

export default function Dashboard() {
    return (
        <AppLayout title="Dashboard">
            <h1 className="text-xl font-medium text-[#1b1b18]">Dashboard</h1>
            <p className="text-sm">You're logged in!</p>
        </AppLayout>
    );
}
