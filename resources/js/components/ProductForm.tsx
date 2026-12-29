import { useState } from 'react';

import type { AdminProduct } from './ProductsTable';
import { getImagePath } from '../utils';

export interface CategoryOption {
    id: number;
    name: string;
    slug: string;
}

interface ImageUploadProps {
    image: string;
    onChange: (value: string) => void;
}

/** Proveedor de imagen configurable: selector de assets locales o URL de Cloudinary. */
export function ImageUpload({ image, onChange }: ImageUploadProps) {
    const [open, setOpen] = useState(false);
    const [url, setUrl] = useState('');
    const localNames = Array.from({ length: 59 }, (_, index) => {
        const prefixes = [
            ['cafe_', 14],
            ['donas_', 14],
            ['galletas_', 6],
            ['hamburguesas_', 8],
            ['pastel_', 6],
            ['pizzas_', 11],
        ] as const;
        let remaining = index + 1;
        for (const [prefix, count] of prefixes) {
            if (remaining <= count) {
                return `${prefix}${String(remaining).padStart(2, '0')}`;
            }
            remaining -= count;
        }
        return 'cafe_01';
    });

    return (
        <div className="space-y-2">
            <label className="block font-bold">Imagen Producto</label>
            <button
                type="button"
                onClick={() => setOpen((current) => !current)}
                className="w-full cursor-pointer border border-neutral-300 bg-slate-100 p-10 text-center"
            >
                <span className="text-4xl">＋</span>
                <span className="block">Agregar Imagen</span>
            </button>
            {open && (
                <div className="space-y-2 rounded bg-slate-50 p-3">
                    <p className="text-sm">Elige un asset local o pega una URL de Cloudinary:</p>
                    <div className="flex flex-wrap gap-1">
                        {localNames.map((name) => (
                            <button
                                key={name}
                                type="button"
                                onClick={() => {
                                    onChange(name);
                                    setOpen(false);
                                }}
                                className="rounded bg-indigo-600 px-2 py-1 text-xs text-white"
                            >
                                {name}
                            </button>
                        ))}
                    </div>
                    <div className="flex gap-2">
                        <input
                            placeholder="https://res.cloudinary.com/..."
                            value={url}
                            onChange={(event) => setUrl(event.target.value)}
                            className="flex-1 rounded border p-2"
                        />
                        <button
                            type="button"
                            onClick={() => {
                                onChange(url.trim());
                                setOpen(false);
                            }}
                            className="rounded bg-indigo-600 px-3 text-white"
                        >
                            Usar URL
                        </button>
                    </div>
                </div>
            )}
            {image && (
                <div>
                    <p className="font-bold">Imagen Actual:</p>
                    <img src={getImagePath(image)} alt="Imagen Actual" className="h-64 w-64 object-contain" />
                </div>
            )}
            <input type="hidden" name="image" value={image} />
        </div>
    );
}

interface Props {
    mode: 'create' | 'edit';
    product: AdminProduct | null;
    categories: CategoryOption[];
    errors: Record<string, string[]>;
    status?: string | null;
}

export function ProductForm({ mode, product, categories, errors, status }: Props) {
    const [image, setImage] = useState(product?.image ?? '');
    const submitLabel = mode === 'create' ? 'Registrar Producto' : 'Guardar Cambios';

    return (
        <form
            method="post"
            action={mode === 'create' ? '/admin/products' : `/admin/products/${product?.id}`}
            className="mx-auto mt-10 max-w-3xl space-y-5 rounded-md bg-white px-5 py-10 shadow-md"
        >
            {mode === 'edit' && <input type="hidden" name="_method" value="PATCH" />}
            <div>
                <label htmlFor="name" className="block font-bold">
                    Nombre:
                </label>
                <input
                    id="name"
                    name="name"
                    defaultValue={product?.name ?? ''}
                    placeholder="Nombre Producto"
                    className="w-full bg-slate-100 p-3"
                />
                {(errors.name ?? []).map((message, index) => (
                    <p key={index} className="text-red-600">
                        {message}
                    </p>
                ))}
            </div>
            <div>
                <label htmlFor="price" className="block font-bold">
                    Precio:
                </label>
                <input
                    id="price"
                    name="price"
                    defaultValue={product?.price ?? ''}
                    placeholder="Precio Producto"
                    className="w-full bg-slate-100 p-3"
                />
                {(errors.price ?? []).map((message, index) => (
                    <p key={index} className="text-red-600">
                        {message}
                    </p>
                ))}
            </div>
            <div>
                <label htmlFor="category_id" className="block font-bold">
                    Categoría:
                </label>
                <select
                    id="category_id"
                    name="category_id"
                    defaultValue={product?.category_id ?? ''}
                    className="w-full bg-slate-100 p-3"
                >
                    <option value=""> -- Seleccione -- </option>
                    {categories.map((category) => (
                        <option key={category.id} value={category.id}>
                            {category.name}
                        </option>
                    ))}
                </select>
                {(errors.category_id ?? []).map((message, index) => (
                    <p key={index} className="text-red-600">
                        {message}
                    </p>
                ))}
            </div>
            <div className="flex items-center gap-2">
                <input
                    id="available"
                    type="checkbox"
                    name="available"
                    defaultChecked={product ? product.available : true}
                    className="h-5 w-5"
                />
                <label htmlFor="available" className="font-bold">
                    Disponible
                </label>
            </div>
            <div>
                <label htmlFor="unavailable_reason" className="block font-bold">
                    Motivo de no disponibilidad
                </label>
                <input
                    id="unavailable_reason"
                    name="unavailable_reason"
                    defaultValue={product?.unavailable_reason ?? ''}
                    placeholder="Opcional"
                    className="w-full bg-slate-100 p-3"
                />
            </div>
            <ImageUpload image={image} onChange={setImage} />
            {(errors.image ?? []).map((message, index) => (
                <p key={index} className="text-red-600">
                    {message}
                </p>
            ))}
            <button
                type="submit"
                className="mt-5 w-full cursor-pointer bg-indigo-600 p-3 uppercase font-bold text-white hover:bg-indigo-800"
            >
                {submitLabel}
            </button>
            {status && <p className="rounded bg-green-100 p-3 text-green-800">{status}</p>}
        </form>
    );
}
