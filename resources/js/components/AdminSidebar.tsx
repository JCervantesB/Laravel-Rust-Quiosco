import { useForm } from '@inertiajs/react';

import { useCart } from '../context/CartContext';

interface Props {
    userName: string;
    userRole: string;
}

export function AdminSidebar({ userName, userRole }: Props) {
    const form = useForm({});
    const { clearOrder } = useCart();

    return (
        <aside className="w-full md:w-72 bg-white">
            <div className="border-b border-gray-200 p-3">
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
            <nav className="flex flex-col">
                <a href="/admin/orders" className="border-t border-gray-200 p-3 font-bold text-lg">
                    Administrar Ordenes
                </a>
                {userRole === 'ADMIN' && (
                    <>
                        <a href="/admin/products" className="border-t border-gray-200 p-3 font-bold text-lg">
                            Administrar Productos
                        </a>
                        <a href="/admin/categories" className="border-t border-gray-200 p-3 font-bold text-lg">
                            Categorías
                        </a>
                        <a href="/admin/users" className="border-t border-gray-200 p-3 font-bold text-lg">
                            Usuarios
                        </a>
                    </>
                )}
            </nav>
        </aside>
    );
}
