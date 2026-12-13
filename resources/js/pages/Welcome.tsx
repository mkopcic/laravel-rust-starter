import { Button, Card, Heading, Link, Text } from '@fluxui-dev/react';
import { Head, usePage } from '@inertiajs/react';

import laravel from '../../images/laravel.svg';

interface Props {
    laravelVersion: string;
}

const features = [
    'Login, registration, password reset and two-factor authentication (Fortify)',
    'Admin and user roles (Spatie Permission)',
    'Activity log of account changes (Spatie Activitylog)',
    'Health checks with an admin dashboard (Spatie Health)',
];

const links = [
    { label: 'Source code on GitHub', href: 'https://github.com/mkopcic/laravel-rust-starter' },
    { label: 'Laravel Rust documentation', href: 'https://laravel.com/rust/docs' },
    { label: 'Flux for React documentation', href: 'https://fluxui.dev/react/docs/installation' },
];

export default function Welcome({ laravelVersion }: Props) {
    const { name, auth } = usePage().props;

    return (
        <div className="flex min-h-dvh flex-col bg-zinc-50 p-6 dark:bg-zinc-900">
            <Head title="Welcome" />

            <header className="flex w-full items-center justify-end gap-2">
                {auth.user ? (
                    <>
                        <Text size="sm" variant="subtle" className="me-2">
                            Signed in as {auth.user.name}
                        </Text>
                        <Button href="/logout" method="post" size="sm" variant="ghost">
                            Log out
                        </Button>
                    </>
                ) : (
                    <Button href="/login" size="sm" variant="ghost">
                        Log in
                    </Button>
                )}
            </header>

            <main className="flex flex-1 items-center justify-center py-10">
                <Card size="lg" className="w-full max-w-lg">
                    <img src={laravel} alt="Laravel" className="h-8 w-auto dark:invert" />

                    <Heading size="lg" level={1} className="mt-8">
                        {name}
                    </Heading>
                    <Text className="mt-2">
                        A starter kit built with Laravel Rust, Inertia and Flux for React, ready for authentication,
                        roles and monitoring.
                    </Text>

                    <ul className="mt-6 flex list-disc flex-col gap-1 ps-5 text-sm text-zinc-600 dark:text-zinc-300">
                        {features.map((feature) => (
                            <li key={feature}>{feature}</li>
                        ))}
                    </ul>

                    <div className="mt-8 flex gap-2">
                        {auth.user ? (
                            <Button href="/dashboard" variant="primary">
                                Go to dashboard
                            </Button>
                        ) : (
                            <>
                                <Button href="/login" variant="primary">
                                    Log in
                                </Button>
                                <Button href="/register">Create an account</Button>
                            </>
                        )}
                    </div>

                    <ul className="mt-8 flex flex-col gap-2">
                        {links.map((link) => (
                            <li key={link.href}>
                                <Link href={link.href} external>
                                    {link.label}
                                </Link>
                            </li>
                        ))}
                    </ul>

                    <Text size="sm" variant="subtle" className="mt-8">
                        Laravel Rust v{laravelVersion}
                    </Text>
                </Card>
            </main>
        </div>
    );
}
