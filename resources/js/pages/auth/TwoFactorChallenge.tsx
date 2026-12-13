import { Button, Input } from '@fluxui-dev/react';
import { Form, Head } from '@inertiajs/react';
import { useState } from 'react';

import AuthLayout from '@/layouts/AuthLayout';

export default function TwoFactorChallenge() {
    const [recovery, setRecovery] = useState(false);

    return (
        <AuthLayout
            title="Two-factor authentication"
            description={
                recovery ? 'Enter one of your emergency recovery codes.' : 'Enter the code from your authenticator app.'
            }
        >
            <Head title="Two-factor authentication" />

            <Form action="/two-factor-challenge" method="post" resetOnError className="flex flex-col gap-6">
                {recovery ? (
                    <Input
                        key="recovery_code"
                        name="recovery_code"
                        label="Recovery code"
                        autoComplete="one-time-code"
                        autoFocus
                        required
                    />
                ) : (
                    <Input
                        key="code"
                        name="code"
                        label="Code"
                        inputMode="numeric"
                        autoComplete="one-time-code"
                        autoFocus
                        required
                    />
                )}

                <Button type="submit" variant="primary" className="w-full">
                    Log in
                </Button>
            </Form>

            <div className="mt-6 text-center text-sm">
                <Button type="button" variant="ghost" size="sm" onClick={() => setRecovery(!recovery)}>
                    {recovery ? 'Use an authentication code' : 'Use a recovery code'}
                </Button>
            </div>
        </AuthLayout>
    );
}
