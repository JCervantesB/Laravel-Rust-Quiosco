import type { ReactNode } from 'react';

import { AdminSidebar } from './AdminSidebar';

interface Props {
    userName: string;
    userRole: string;
    children: ReactNode;
}

export function AdminLayout({ userName, userRole, children }: Props) {
    return (
        <div className="flex min-h-screen flex-col bg-gray-100 md:flex-row">
            <AdminSidebar userName={userName} userRole={userRole} />
            <main className="flex-1 bg-gray-100 p-5 md:h-screen md:overflow-y-scroll">{children}</main>
        </div>
    );
}
