interface Props {
    page: number;
    totalPages: number;
}

export function ProductsPagination({ page, totalPages }: Props) {
    const pages = Array.from({ length: Math.max(0, totalPages) }, (_, index) => index + 1);
    const link = 'bg-white px-4 py-2 text-sm text-gray-900 ring-1 ring-inset ring-gray-300';

    return (
        <div className="flex justify-center py-10">
            <nav className="flex gap-1">
                {page > 1 && (
                    <a href={`/admin/products?page=${page - 1}`} className={link}>
                        «
                    </a>
                )}
                {pages.map((n) => (
                    <a
                        key={n}
                        href={`/admin/products?page=${n}`}
                        className={`${link} ${n === page ? 'font-black' : ''}`}
                    >
                        {n}
                    </a>
                ))}
                {page < totalPages && (
                    <a href={`/admin/products?page=${page + 1}`} className={link}>
                        »
                    </a>
                )}
            </nav>
        </div>
    );
}
