import { Dropdown, Header, Main, Profile, Sidebar, Spacer } from '@fluxui-dev/react';
import {
    ArrowRightStartOnRectangleIcon,
    Bars2Icon,
    BookOpenIcon,
    ClipboardDocumentListIcon,
    CodeBracketIcon,
    Cog6ToothIcon,
    HeartIcon,
    HomeIcon,
} from '@fluxui-dev/react/icons';
import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

export default function AppLayout({ children }: { children: ReactNode }) {
    const { name, auth } = usePage().props;
    const user = auth.user!;

    return (
        <div className="min-h-dvh bg-zinc-50 dark:bg-zinc-900">
            <Sidebar sticky collapsible className="bg-zinc-50 dark:bg-zinc-900">
                <Sidebar.Header>
                    <Sidebar.Brand
                        href="/dashboard"
                        name={name}
                        logo={<span className="font-semibold">{name.charAt(0)}</span>}
                        logoClassName="bg-accent text-accent-foreground"
                    />
                    <Sidebar.Collapse className="in-data-flux-sidebar-on-desktop:not-in-data-flux-sidebar-collapsed-desktop:-mr-2" />
                </Sidebar.Header>

                <Sidebar.Nav>
                    <Sidebar.Item icon={HomeIcon} href="/dashboard">
                        Dashboard
                    </Sidebar.Item>
                    <Sidebar.Item icon={Cog6ToothIcon} href="/settings">
                        Settings
                    </Sidebar.Item>
                </Sidebar.Nav>

                {auth.is_admin && (
                    <Sidebar.Nav>
                        <Sidebar.Item icon={ClipboardDocumentListIcon} href="/admin/activity">
                            Activity log
                        </Sidebar.Item>
                        {/* Health is a server-rendered page, not an Inertia page: open it in a new tab. */}
                        <Sidebar.Item icon={HeartIcon} href="/admin/health" target="_blank">
                            Health
                        </Sidebar.Item>
                    </Sidebar.Nav>
                )}

                <Sidebar.Spacer />

                <Sidebar.Nav>
                    <Sidebar.Item
                        icon={CodeBracketIcon}
                        href="https://github.com/laravel/laravel-rust-flux-react"
                        target="_blank"
                    >
                        Repository
                    </Sidebar.Item>
                    <Sidebar.Item icon={BookOpenIcon} href="https://laravel.com/rust/docs" target="_blank">
                        Documentation
                    </Sidebar.Item>
                </Sidebar.Nav>

                <Dropdown position="top" align="start" className="max-lg:hidden">
                    <Dropdown.Trigger>
                        <Sidebar.Profile name={user.name} />
                    </Dropdown.Trigger>
                    <UserMenu />
                </Dropdown>
            </Sidebar>

            <Header className="bg-white lg:hidden dark:bg-zinc-800">
                <Sidebar.Toggle className="lg:hidden" icon={Bars2Icon} inset="left" />
                <Spacer />
                <Dropdown position="top" align="end">
                    <Dropdown.Trigger>
                        <Profile name={user.name} />
                    </Dropdown.Trigger>
                    <UserMenu />
                </Dropdown>
            </Header>

            <Main inset className="lg:ms-0">
                {children}
            </Main>
        </div>
    );
}

function UserMenu() {
    return (
        <Dropdown.Menu>
            <Dropdown.Item href="/settings" icon={Cog6ToothIcon}>
                Settings
            </Dropdown.Item>
            <Dropdown.Item href="/logout" method="post" icon={ArrowRightStartOnRectangleIcon}>
                Log out
            </Dropdown.Item>
        </Dropdown.Menu>
    );
}
