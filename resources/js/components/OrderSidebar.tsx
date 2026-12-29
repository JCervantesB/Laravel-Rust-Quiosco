import { CategoryIcon } from './CategoryIcon';

export interface CategoryItem {
    id: number;
    name: string;
    slug: string;
}

interface Props {
    categories: CategoryItem[];
    activeSlug: string;
}

export function OrderSidebar({ categories, activeSlug }: Props) {
    return (
        <aside className="bg-white md:h-screen md:w-72">
            <div className="mt-5 flex justify-center">
                <img src="/logo.svg" alt="Logotipo Fresh Coffee" className="h-40 w-40" />
            </div>
            <nav className="flex flex-col">
                {categories.map((category, index) => (
                    <CategoryIcon
                        key={category.id}
                        name={category.name}
                        slug={category.slug}
                        href={`/order/${category.slug}`}
                        active={category.slug === activeSlug}
                        last={index === categories.length - 1}
                    />
                ))}
            </nav>
        </aside>
    );
}
