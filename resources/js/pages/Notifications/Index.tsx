import { Form } from '@inertiajs/react';

import { Button } from '../../components/button';
import { EmptyState } from '../../components/empty_state';
import { KIND_LABELS } from '../../components/kind_labels';

type NotificationItem = {
    id: number;
    read_at: string | null;
    journey_event: { kind: string; summary: string; created_at: string };
};

type Props = { notifications: NotificationItem[] };

/// The notifications list: everything the kiln addressed to you, sourced
/// from the journey log. Marking all read is explicit.
export default function NotificationsIndex({ notifications }: Props) {
    const unread = notifications.filter((notification) => !notification.read_at).length;

    return (
        <div className="mx-auto max-w-3xl">
            <div className="flex items-center justify-between">
                <h1 className="font-mono text-2xl text-ember-bright">notifications</h1>
                {unread > 0 && (
                    <Form action="/notifications/read-all" method="post">
                        {({ processing }) => (
                            <Button
                                type="submit"
                                variant="secondary"
                                processing={processing}
                                className="px-3 py-1.5 text-xs"
                            >
                                mark all read ({unread})
                            </Button>
                        )}
                    </Form>
                )}
            </div>
            <p className="mt-1 text-sm text-kiln-muted">
                What happened while you were away — every entry comes from the journey.
            </p>

            {notifications.length === 0 && (
                <EmptyState hint="Nothing yet — notifications arrive as your changes move through the kiln." />
            )}

            <ul className="mt-8 space-y-1">
                {notifications.map((notification) => (
                    <li
                        key={notification.id}
                        className={`flex items-baseline gap-2 rounded-md border px-4 py-2.5 ${
                            notification.read_at ? 'border-kiln-border' : 'border-ember/40 bg-ember/5'
                        }`}
                    >
                        <span className="font-mono text-xs text-ember-bright">
                            {KIND_LABELS[notification.journey_event.kind] ?? notification.journey_event.kind}
                        </span>
                        <span className={`text-sm ${notification.read_at ? 'text-kiln-dim' : 'text-kiln-text'}`}>
                            {notification.journey_event.summary}
                        </span>
                        <span className="ml-auto font-mono text-xs text-kiln-muted">
                            {new Date(notification.journey_event.created_at).toLocaleString()}
                        </span>
                    </li>
                ))}
            </ul>
        </div>
    );
}
