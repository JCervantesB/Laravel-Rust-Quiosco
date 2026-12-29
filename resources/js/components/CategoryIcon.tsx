interface Props {
    name: string;
    slug: string;
    href: string;
    active: boolean;
    last: boolean;
}

export function CategoryIcon({ name, slug, href, active, last }: Props) {
    return (
        <a
            href={href}
            className={`flex items-center gap-3 border-t border-gray-200 p-3 text-xl font-bold ${active ? 'bg-amber-400' : ''} ${last ? 'border-b' : ''}`}
        >
            <img src={`/icon_${slug}.svg`} alt={name} className="h-16 w-16" />
            <span>{name}</span>
        </a>
    );
}
