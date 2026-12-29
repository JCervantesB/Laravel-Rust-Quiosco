import { useForm, usePage } from '@inertiajs/react';

import { useCart } from '../context/CartContext';

interface Props {
    userName: string;
    userRole: string;
}

interface AdminLink {
    url: string;
    label: string;
    adminOnly?: boolean;
    external?: boolean;
}

const LINKS: AdminLink[] = [
    { url: '/admin/orders', label: 'Ordenes' },
    { url: '/admin/products', label: 'Productos' },
    { url: '/order/cafe', label: 'Ver Quiosco', external: true },
    { url: '/admin/categories', label: 'Categorías', adminOnly: true },
    { url: '/admin/users', label: 'Usuarios', adminOnly: true },
];

function AdminRoute({ link, pathname }: { link: AdminLink; pathname: string }) {
    const active = pathname.startsWith(link.url);
    return (
        <a
            href={link.url}
            target={link.external ? '_blank' : undefined}
            className={`border-t border-gray-200 p-3 font-bold text-lg last-of-type:border-b ${
                active ? 'bg-amber-400' : ''
            }`}
        >
            {link.label}
        </a>
    );
}

export function AdminSidebar({ userName, userRole }: Props) {
    const form = useForm({});
    const { clearOrder } = useCart();
    const page = usePage();
    const pathname = typeof window !== 'undefined' ? window.location.pathname : page.url;

    return (
        <aside className="w-full md:h-screen md:w-72 md:overflow-y-scroll bg-white">
            <div className="flex justify-center p-5">
                <img src="/logo.svg" alt="Logo" className="h-24" />
            </div>
            <p className="mt-10 text-center text-sm font-bold uppercase text-gray-600">NAVEGACIÓN</p>
            <nav className="mt-5 flex flex-col">
                {LINKS.filter((link) => !link.adminOnly || userRole === 'ADMIN').map((link) => (
                    <AdminRoute key={link.url} link={link} pathname={pathname} />
                ))}
            </nav>
            <div className="mt-10 border-t border-gray-200 p-3">
                <p className="text-sm font-bold">{userName}</p>
                <p className="text-xs text-gray-600">{userRole}</p>
                <button
                    type="button"
                    className="mt-2 text-sm font-bold text-red-600"
                    onClick={() => {
                        clearOrder();
                        form.post('/logout');
                    }}
                >
                    Cerrar sesión
                </button>
            </div>
        </aside>
    );
}
