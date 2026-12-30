import { Form, Link } from '@inertiajs/react';

import { Button } from '../../components/button';
import { EmptyState } from '../../components/empty_state';
import { kindLabel } from '../../components/kind_labels';

type NotificationItem = {
    id: number;
    read_at: string | null;
    link: string;
    journey_event: { id: number; kind: string; summary: string; created_at: string };
};

type Paginator<T> = {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    prev_page_url: string | null;
    next_page_url: string | null;
    links: { url: string | null; label: string; page: number | null; active: boolean }[];
};

type Props = { notification_items: Paginator<NotificationItem> };

/// The notifications list: everything the kiln addressed to you, sourced
/// from the history log. Read semantics: opening a notification marks that
/// one read and opens its target; "mark all read" is the only bulk action,
/// and viewing this page never marks anything read on its own.
export default function NotificationsIndex({ notification_items: paginator }: Props) {
    const notifications = paginator.data;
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
                What happened while you were away — every entry comes from the history and opens its target.
            </p>

            {notifications.length === 0 && (
                <EmptyState hint="Nothing yet — notifications arrive as your changes move through the kiln." />
            )}

            <ul className="mt-8 space-y-1">
                {notifications.map((notification) => (
                    <li key={notification.id}>
                        <Link
                            href={`/notifications/${notification.id}/read`}
                            method="post"
                            data={{ next: notification.link }}
                            className={`flex flex-wrap items-baseline gap-2 rounded-md border px-4 py-2.5 ${
                                notification.read_at ? 'border-kiln-border' : 'border-ember/40 bg-ember/5'
                            }`}
                        >
                            <span className="shrink-0 font-mono text-xs text-ember-bright">
                                {kindLabel(notification.journey_event.kind)}
                            </span>
                            <span
                                className={`min-w-0 break-words text-sm underline decoration-dotted underline-offset-2 ${
                                    notification.read_at ? 'text-kiln-dim' : 'text-kiln-text'
                                }`}
                            >
                                {notification.journey_event.summary}
                            </span>
                            <span className="ml-auto shrink-0 font-mono text-xs text-kiln-muted">
                                {new Date(notification.journey_event.created_at).toLocaleString()}
                            </span>
                        </Link>
                    </li>
                ))}
            </ul>

            {paginator.last_page > 1 && (
                <nav className="mt-4 flex flex-wrap items-center gap-1" aria-label="notification pages">
                    {paginator.links.map((link, index) =>
                        link.url === null ? (
                            <span key={index} className="px-2 py-1 font-mono text-xs text-kiln-muted">
                                {link.label}
                            </span>
                        ) : (
                            <Link
                                key={index}
                                href={link.url}
                                className={`px-2 py-1 font-mono text-xs ${
                                    link.active
                                        ? 'border-b-2 border-ember text-ember-bright'
                                        : 'text-kiln-muted hover:text-kiln-text'
                                }`}
                            >
                                {link.label}
                            </Link>
                        ),
                    )}
                </nav>
            )}
        </div>
    );
}
