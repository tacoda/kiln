import { Form, Link } from '@inertiajs/react';

import { Button } from '../../components/button';
import { EmptyState } from '../../components/empty_state';
import { kindLabel } from '../../components/kind_labels';

type NotificationItem = {
    id: number;
    read_at: string | null;
    journey_event: { kind: string; summary: string; change_request_id: number | null; created_at: string };
};

type Props = { notification_items: NotificationItem[] };

/// The notifications list: everything the kiln addressed to you, sourced
/// from the history log. Marking all read is explicit.
export default function NotificationsIndex({ notification_items: notifications }: Props) {
    const unread = notifications.filter((notification) => !notification.read_at).length;

    return (
        <div className="mx-auto max-w-3xl">
            <div className="flex flex-wrap items-center justify-between gap-2">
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
                What happened while you were away — every entry comes from the history.
            </p>

            {notifications.length === 0 && (
                <EmptyState hint="Nothing yet — notifications arrive as your changes move through the kiln." />
            )}

            <ul className="mt-8 space-y-1">
                {notifications.map((notification) => (
                    <li
                        key={notification.id}
                        className={`flex flex-wrap items-baseline gap-2 rounded-md border px-4 py-2.5 ${
                            notification.read_at ? 'border-kiln-border' : 'border-ember/40 bg-ember/5'
                        }`}
                    >
                        <span className="shrink-0 font-mono text-xs text-ember-bright">
                            {kindLabel(notification.journey_event.kind)}
                        </span>
                        <span
                            className={`min-w-0 break-words text-sm ${notification.read_at ? 'text-kiln-dim' : 'text-kiln-text'}`}
                        >
                            {notification.journey_event.change_request_id != null ? (
                                <Link
                                    href={`/change-requests/${notification.journey_event.change_request_id}`}
                                    className="underline decoration-dotted underline-offset-2 hover:text-ember-bright"
                                >
                                    {notification.journey_event.summary}
                                </Link>
                            ) : (
                                notification.journey_event.summary
                            )}
                        </span>
                        <span className="ml-auto shrink-0 font-mono text-xs text-kiln-muted">
                            {new Date(notification.journey_event.created_at).toLocaleString()}
                        </span>
                    </li>
                ))}
            </ul>
        </div>
    );
}
