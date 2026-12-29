import { Head, router, useForm } from '@inertiajs/react';

import { AdminSidebar } from '../../components/AdminSidebar';

interface UserRow {
    id: number;
    name: string;
    email: string;
    role: string;
    active: boolean;
    created_at: string;
}

interface Props {
    userName: string;
    userRole: string;
    users: UserRow[];
    errors: Record<string, string>;
}

export default function Users({ userName, userRole, users, errors }: Props) {
    const createForm = useForm({ name: '', email: '', password: '', role: 'COCINA' });

    return (
        <>
            <Head title="Usuarios" />
            <div className="flex min-h-screen flex-col md:flex-row bg-gray-100">
                <AdminSidebar userName={userName} userRole={userRole} />
                <main className="flex-1 space-y-8 p-5">
                    <h1 className="text-2xl font-bold">Usuarios del personal</h1>
                    <table className="w-full bg-white text-left">
                        <thead>
                            <tr className="border-b">
                                <th className="p-2">Nombre</th>
                                <th className="p-2">Correo</th>
                                <th className="p-2">Rol</th>
                                <th className="p-2">Activo</th>
                                <th className="p-2">Editar</th>
                            </tr>
                        </thead>
                        <tbody>
                            {users.map((user) => (
                                <tr key={user.id} className="border-b">
                                    <td className="p-2">{user.name}</td>
                                    <td className="p-2">{user.email}</td>
                                    <td className="p-2">{user.role}</td>
                                    <td className="p-2">{user.active ? 'Sí' : 'No'}</td>
                                    <td className="p-2">
                                        <form
                                            onSubmit={(event) => {
                                                event.preventDefault();
                                                router.patch(`/admin/users/${user.id}`, {
                                                    id: user.id,
                                                    name: user.name,
                                                    role: user.role,
                                                    active: !user.active,
                                                });
                                            }}
                                        >
                                            <button type="submit" className="text-indigo-600 underline">
                                                {user.active ? 'Desactivar' : 'Activar'}
                                            </button>
                                        </form>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                    <form
                        className="max-w-md space-y-3 bg-white p-5"
                        onSubmit={(event) => {
                            event.preventDefault();
                            createForm.post('/admin/users');
                        }}
                    >
                        <h2 className="text-xl font-bold">Crear cuenta</h2>
                        <input
                            placeholder="Nombre"
                            value={createForm.data.name}
                            onChange={(event) => createForm.setData('name', event.target.value)}
                            className="w-full rounded border p-2"
                        />
                        <input
                            type="email"
                            placeholder="Correo"
                            value={createForm.data.email}
                            onChange={(event) => createForm.setData('email', event.target.value)}
                            className="w-full rounded border p-2"
                        />
                        <input
                            type="password"
                            placeholder="Contraseña"
                            value={createForm.data.password}
                            onChange={(event) => createForm.setData('password', event.target.value)}
                            className="w-full rounded border p-2"
                        />
                        <select
                            value={createForm.data.role}
                            onChange={(event) => createForm.setData('role', event.target.value)}
                            className="w-full rounded border p-2"
                        >
                            <option value="COCINA">COCINA</option>
                            <option value="ADMIN">ADMIN</option>
                        </select>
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
