import { Button, Callout, Card, Heading, Input, Separator, Text } from '@fluxui-dev/react';
import { Form, Head, router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import AppLayout from '@/layouts/AppLayout';

interface Props {
    two_factor_enabled: boolean;
    two_factor_pending: boolean;
}

// Fortify's JSON routes (QR code, recovery codes) answer 423 when the password must be confirmed first.
async function getJson<T>(url: string): Promise<T | null> {
    const response = await fetch(url, { headers: { Accept: 'application/json' }, credentials: 'same-origin' });

    if (response.status === 423) {
        router.visit('/user/confirm-password');
        return null;
    }

    return response.ok ? ((await response.json()) as T) : null;
}

// Fortify flashes these status keys after its actions.
const statuses: Record<string, string> = {
    'profile-information-updated': 'Profile saved.',
    'password-updated': 'Password updated.',
    'two-factor-authentication-enabled':
        'Scan the QR code and confirm with a code to finish enabling two-factor authentication.',
    'two-factor-authentication-confirmed': 'Two-factor authentication is enabled.',
    'two-factor-authentication-disabled': 'Two-factor authentication is disabled.',
    'recovery-codes-generated': 'New recovery codes generated.',
};

export default function Settings({ two_factor_enabled, two_factor_pending }: Props) {
    const { auth, status } = usePage().props;
    const user = auth.user!;

    return (
        <AppLayout>
            <Head title="Settings" />

            <Heading size="xl" level={1}>
                Settings
            </Heading>
            <Text className="mt-2 mb-6 text-base">Profile, password and two-factor authentication.</Text>

            {status && <Callout variant="success" heading={statuses[status] ?? status} className="mb-6" />}

            <Separator variant="subtle" />

            <div className="mt-6 grid max-w-2xl gap-6">
                <Card>
                    <Heading>Profile</Heading>
                    <Form
                        action="/user/profile-information"
                        method="put"
                        errorBag="updateProfileInformation"
                        options={{ preserveScroll: true }}
                        className="mt-4 flex flex-col gap-4"
                    >
                        <Input name="name" label="Name" defaultValue={user.name} autoComplete="name" required />
                        <Input
                            name="email"
                            type="email"
                            label="Email address"
                            defaultValue={user.email}
                            autoComplete="email"
                            required
                        />
                        <div>
                            <Button type="submit" variant="primary">
                                Save
                            </Button>
                        </div>
                    </Form>
                </Card>

                <Card>
                    <Heading>Password</Heading>
                    <Form
                        action="/user/password"
                        method="put"
                        errorBag="updatePassword"
                        options={{ preserveScroll: true }}
                        resetOnSuccess
                        resetOnError
                        className="mt-4 flex flex-col gap-4"
                    >
                        <Input
                            name="current_password"
                            type="password"
                            label="Current password"
                            autoComplete="current-password"
                            viewable
                            required
                        />
                        <Input
                            name="password"
                            type="password"
                            label="New password"
                            autoComplete="new-password"
                            viewable
                            required
                        />
                        <Input
                            name="password_confirmation"
                            type="password"
                            label="Confirm new password"
                            autoComplete="new-password"
                            viewable
                            required
                        />
                        <div>
                            <Button type="submit" variant="primary">
                                Update password
                            </Button>
                        </div>
                    </Form>
                </Card>

                <TwoFactor enabled={two_factor_enabled} pending={two_factor_pending} />
            </div>
        </AppLayout>
    );
}

function TwoFactor({ enabled, pending }: { enabled: boolean; pending: boolean }) {
    const [qr, setQr] = useState<string | null>(null);
    const [secret, setSecret] = useState<string | null>(null);
    const [codes, setCodes] = useState<string[] | null>(null);

    useEffect(() => {
        if (!pending) return;
        void getJson<{ svg: string }>('/user/two-factor-qr-code').then((data) => setQr(data?.svg ?? null));
        void getJson<{ secretKey: string }>('/user/two-factor-secret-key').then((data) =>
            setSecret(data?.secretKey ?? null),
        );
    }, [pending]);

    const showCodes = () => void getJson<string[]>('/user/two-factor-recovery-codes').then(setCodes);

    return (
        <Card>
            <Heading>Two-factor authentication</Heading>

            {!enabled && !pending && (
                <>
                    <Text className="mt-2">
                        Add a second step to your login with an authenticator app (Google Authenticator, 1Password,
                        Authy...).
                    </Text>
                    <Button
                        className="mt-4"
                        variant="primary"
                        onClick={() => router.post('/user/two-factor-authentication', {}, { preserveScroll: true })}
                    >
                        Enable
                    </Button>
                </>
            )}

            {pending && (
                <>
                    <Text className="mt-2">
                        Scan the QR code with your authenticator app, or enter the setup key, then confirm with a code
                        from the app.
                    </Text>
                    {qr && <div className="mt-4 w-48 rounded bg-white p-2" dangerouslySetInnerHTML={{ __html: qr }} />}
                    {secret && (
                        <Text className="mt-2 font-mono text-sm">
                            Setup key: <span className="select-all">{secret}</span>
                        </Text>
                    )}
                    <Form
                        action="/user/confirmed-two-factor-authentication"
                        method="post"
                        errorBag="confirmTwoFactorAuthentication"
                        options={{ preserveScroll: true }}
                        resetOnError
                        className="mt-4 flex flex-col gap-4"
                    >
                        <Input name="code" label="Code" inputMode="numeric" autoComplete="one-time-code" required />
                        <div className="flex gap-2">
                            <Button type="submit" variant="primary">
                                Confirm
                            </Button>
                            <Button
                                type="button"
                                variant="ghost"
                                onClick={() =>
                                    router.delete('/user/two-factor-authentication', { preserveScroll: true })
                                }
                            >
                                Cancel
                            </Button>
                        </div>
                    </Form>
                </>
            )}

            {enabled && (
                <>
                    <Text className="mt-2">Two-factor authentication is enabled.</Text>

                    {codes && (
                        <div className="mt-4 rounded-lg bg-zinc-100 p-4 font-mono text-sm dark:bg-zinc-800">
                            <Text className="mb-2 font-sans">
                                Store these recovery codes somewhere safe. Each code works once.
                            </Text>
                            {codes.map((code) => (
                                <div key={code} className="select-all">
                                    {code}
                                </div>
                            ))}
                        </div>
                    )}

                    <div className="mt-4 flex flex-wrap gap-2">
                        <Button onClick={showCodes}>Show recovery codes</Button>
                        <Button
                            onClick={() =>
                                router.post(
                                    '/user/two-factor-recovery-codes',
                                    {},
                                    {
                                        preserveScroll: true,
                                        onSuccess: showCodes,
                                    },
                                )
                            }
                        >
                            Regenerate codes
                        </Button>
                        <Button
                            variant="danger"
                            onClick={() => router.delete('/user/two-factor-authentication', { preserveScroll: true })}
                        >
                            Disable
                        </Button>
                    </div>
                </>
            )}
        </Card>
    );
}
