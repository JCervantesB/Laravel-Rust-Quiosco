// Convenciones globales (REQ-TR-01, REQ-TR-03).

const CURRENCY_FORMAT = new Intl.NumberFormat('en-US', {
    style: 'currency',
    currency: 'USD',
});

export function formatCurrency(value: number): string {
    return CURRENCY_FORMAT.format(value);
}

export function getImagePath(path: string): string {
    if (path.startsWith('https://res.cloudinary.com')) {
        return path;
    }
    return `/products/${path}.jpg`;
}
