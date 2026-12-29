import { Head, router, useForm } from '@inertiajs/react';

import { AdminSidebar } from '../../components/AdminSidebar';

interface CategoryRow {
    id: number;
    name: string;
    slug: string;
    icon: string | null;
    active: boolean;
    sort_order: number;
    product_count: number;
}

interface Props {
    userName: string;
    userRole: string;
    categories: CategoryRow[];
    errors: Record<string, string>;
}

export default function Categories({ userName, userRole, categories, errors }: Props) {
    const form = useForm({ name: '', slug: '', sort_order: 0 });

    return (
        <>
            <Head title="Categorías" />
            <div className="flex min-h-screen flex-col md:flex-row bg-gray-100">
                <AdminSidebar userName={userName} userRole={userRole} />
                <main className="flex-1 space-y-8 p-5">
                    <h1 className="text-2xl font-bold">Administrar Categorías</h1>
                    <table className="w-full bg-white text-left">
                        <thead>
                            <tr className="border-b">
                                <th className="p-2">id</th>
                                <th className="p-2">Nombre</th>
                                <th className="p-2">Slug</th>
                                <th className="p-2"># productos</th>
                                <th className="p-2">Activa</th>
                                <th className="p-2">sortOrder</th>
                                <th className="p-2">Acciones</th>
                            </tr>
                        </thead>
                        <tbody>
                            {categories.map((category) => (
                                <tr key={category.id} className="border-b">
                                    <td className="p-2">{category.id}</td>
                                    <td className="p-2">{category.name}</td>
                                    <td className="p-2">{category.slug}</td>
                                    <td className="p-2">{category.product_count}</td>
                                    <td className="p-2">{category.active ? 'Sí' : 'No'}</td>
                                    <td className="p-2">{category.sort_order}</td>
                                    <td className="p-2 flex gap-2">
                                        <button
                                            type="button"
                                            className="text-indigo-600 underline"
                                            onClick={() =>
                                                router.patch(`/admin/categories/${category.id}/toggle`, {
                                                    active: !category.active,
                                                })
                                            }
                                        >
                                            {category.active ? 'Desactivar' : 'Activar'}
                                        </button>
                                        <button
                                            type="button"
                                            className="text-red-600 underline"
                                            onClick={() => router.delete(`/admin/categories/${category.id}`)}
                                        >
                                            Eliminar
                                        </button>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                    <form
                        className="max-w-md space-y-3 bg-white p-5"
                        onSubmit={(event) => {
                            event.preventDefault();
                            form.post('/admin/categories');
                        }}
                    >
                        <h2 className="text-xl font-bold">Crear categoría</h2>
                        <input
                            placeholder="Nombre"
                            value={form.data.name}
                            onChange={(event) => form.setData('name', event.target.value)}
                            className="w-full rounded border p-2"
                        />
                        <input
                            placeholder="Slug"
                            value={form.data.slug}
                            onChange={(event) => form.setData('slug', event.target.value)}
                            className="w-full rounded border p-2"
                        />
                        <input
                            type="number"
                            value={form.data.sort_order}
                            onChange={(event) => form.setData('sort_order', Number(event.target.value))}
                            className="w-full rounded border p-2"
                        />
                        <button type="submit" className="rounded bg-indigo-600 p-2 font-bold text-white">
                            Crear
                        </button>
                        {Object.values(errors).map((message, index) => (
                            <p key={index} className="text-red-600">
                                {message}
                            </p>
                        ))}
                    </form>
                </main>
            </div>
        </>
    );
}
