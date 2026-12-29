import { useState } from 'react';
import { router } from '@inertiajs/react';

interface Props {
    errors: Record<string, string[]>;
}

export function ProductSearchForm({ errors }: Props) {
    const [search, setSearch] = useState('');
    const [emptyError, setEmptyError] = useState('');

    return (
        <form
            className="flex gap-2"
            onSubmit={(event) => {
                event.preventDefault();
                if (!search.trim()) {
                    setEmptyError('La búsqueda no puede ir vacia');
                    return;
                }
                setEmptyError('');
                router.get(`/admin/products/search?search=${encodeURIComponent(search.trim())}`);
            }}
        >
            <div>
                <input
                    name="search"
                    placeholder="Buscar Producto"
                    value={search}
                    onChange={(event) => setSearch(event.target.value)}
                    className="w-full p-2 placeholder-gray-400"
                />
                {emptyError && <p className="text-red-600">{emptyError}</p>}
                {(errors.search ?? []).map((message, index) => (
                    <p key={index} className="text-red-600">
                        {message}
                    </p>
                ))}
            </div>
            <button type="submit" className="cursor-pointer bg-indigo-600 p-2 uppercase text-white">
                Buscar
            </button>
        </form>
    );
}
