import { Button, Input } from '@fluxui-dev/react';
import { Form, Head } from '@inertiajs/react';

import AuthLayout from '@/layouts/AuthLayout';

export default function ConfirmPassword() {
    return (
        <AuthLayout
            title="Confirm your password"
            description="This is a secure area of the application. Please confirm your password before continuing."
        >
            <Head title="Confirm password" />

            <Form
                action="/user/confirm-password"
                method="post"
                resetOnError={['password']}
                className="flex flex-col gap-6"
            >
                <Input
                    name="password"
                    type="password"
                    label="Password"
                    placeholder="Password"
                    autoComplete="current-password"
                    autoFocus
                    viewable
                    required
                />

                <Button type="submit" variant="primary" className="w-full">
                    Confirm password
                </Button>
            </Form>
        </AuthLayout>
    );
}
