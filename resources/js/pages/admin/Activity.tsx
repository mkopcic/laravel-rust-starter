import { Badge, Heading, Table, Text } from '@fluxui-dev/react';
import { Head } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';

interface Activity {
    id: number;
    log_name: string | null;
    description: string;
    event: string | null;
    causer_type: string | null;
    causer_id: string | number | null;
    created_at: string;
}

export default function ActivityIndex({ activities }: { activities: Activity[] }) {
    return (
        <AppLayout>
            <Head title="Activity log" />

            <Heading size="xl" level={1}>
                Activity log
            </Heading>
            <Text className="mt-2 mb-6 text-base">The 50 newest entries (Spatie Activitylog).</Text>

            {activities.length === 0 ? (
                <Text>No activity yet.</Text>
            ) : (
                <Table>
                    <Table.Columns>
                        <Table.Column>When</Table.Column>
                        <Table.Column>Log</Table.Column>
                        <Table.Column>Event</Table.Column>
                        <Table.Column>Description</Table.Column>
                        <Table.Column>Causer</Table.Column>
                    </Table.Columns>
                    <Table.Rows>
                        {activities.map((activity) => (
                            <Table.Row key={activity.id}>
                                <Table.Cell>{new Date(activity.created_at).toLocaleString()}</Table.Cell>
                                <Table.Cell>{activity.log_name ?? '-'}</Table.Cell>
                                <Table.Cell>{activity.event && <Badge size="sm">{activity.event}</Badge>}</Table.Cell>
                                <Table.Cell variant="strong">{activity.description}</Table.Cell>
                                <Table.Cell>
                                    {activity.causer_type ? `${activity.causer_type} #${activity.causer_id}` : '-'}
                                </Table.Cell>
                            </Table.Row>
                        ))}
                    </Table.Rows>
                </Table>
            )}
        </AppLayout>
    );
}
