import { Form } from '@inertiajs/react';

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
                <h1 className="font-mono text-2xl text-amber-400">notifications</h1>
                {unread > 0 && (
                    <Form action="/notifications/read-all" method="post">
                        {({ processing }) => (
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md border border-zinc-700 px-3 py-1.5 font-mono text-xs text-zinc-300 hover:border-zinc-500 disabled:opacity-50"
                            >
                                mark all read ({unread})
                            </button>
                        )}
                    </Form>
                )}
            </div>
            <p className="mt-1 text-sm text-zinc-500">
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
                            notification.read_at ? 'border-zinc-800' : 'border-amber-500/40 bg-amber-500/5'
                        }`}
                    >
                        <span className="font-mono text-xs text-amber-400">
                            {KIND_LABELS[notification.journey_event.kind] ?? notification.journey_event.kind}
                        </span>
                        <span className={`text-sm ${notification.read_at ? 'text-zinc-400' : 'text-zinc-200'}`}>
                            {notification.journey_event.summary}
                        </span>
                        <span className="ml-auto font-mono text-xs text-zinc-600">
                            {new Date(notification.journey_event.created_at).toLocaleString()}
                        </span>
                    </li>
                ))}
            </ul>
        </div>
    );
}
