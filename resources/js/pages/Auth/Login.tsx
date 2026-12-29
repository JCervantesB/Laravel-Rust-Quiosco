import { Head, useForm } from '@inertiajs/react';

interface Props {
    errors: Record<string, string>;
}

export default function Login({ errors }: Props) {
    const form = useForm({ email: '', password: '' });

    return (
        <>
            <Head title="Iniciar sesión" />
            <div className="flex min-h-screen items-center justify-center bg-gray-100 p-5">
                <form
                    className="w-full max-w-md space-y-5 rounded bg-white p-8 shadow"
                    onSubmit={(event) => {
                        event.preventDefault();
                        form.post('/login');
                    }}
                >
                    <h1 className="text-center text-3xl font-black">Iniciar sesión</h1>
                    <div>
                        <label htmlFor="email" className="block font-bold">
                            Correo
                        </label>
                        <input
                            id="email"
                            type="email"
                            name="email"
                            value={form.data.email}
                            onChange={(event) => form.setData('email', event.target.value)}
                            className="mt-1 w-full rounded border border-gray-300 p-2"
                        />
                        {errors.email && <p className="mt-1 text-red-600">{errors.email}</p>}
                    </div>
                    <div>
                        <label htmlFor="password" className="block font-bold">
                            Contraseña
                        </label>
                        <input
                            id="password"
                            type="password"
                            name="password"
                            value={form.data.password}
                            onChange={(event) => form.setData('password', event.target.value)}
                            className="mt-1 w-full rounded border border-gray-300 p-2"
                        />
                        {errors.password && <p className="mt-1 text-red-600">{errors.password}</p>}
                    </div>
                    <button
                        type="submit"
                        className="w-full rounded bg-indigo-600 p-3 font-bold text-white hover:bg-indigo-800"
                    >
                        Ingresar
                    </button>
                </form>
            </div>
        </>
    );
}
