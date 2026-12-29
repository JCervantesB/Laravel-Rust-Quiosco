import { expect, test } from '@playwright/test';

interface ReadyOrder {
    ticketNumber: string;
    name: string;
    deliveredAt: string | null;
}

test('ciclo completo: público paga, COCINA prepara, público ve el ticket y COCINA entrega', async ({
    page,
    request,
}) => {
    const clientName = `E2E Cliente ${Date.now()}`;

    // 1. PÚBLICO: /order/cafe -> carrito -> pago -> ticket.
    await page.goto('/');
    await expect(page).toHaveURL(/\/order\/cafe/);
    await expect(page.getByRole('heading', { name: /Elige y personaliza tu pedido/ })).toBeVisible();
    await page.getByRole('button', { name: 'Agregar' }).first().click();
    await expect(page.getByText('Total a pagar:')).toBeVisible();
    await page.getByPlaceholder('Tu Nombre').fill(clientName);
    await page.getByRole('button', { name: 'Confirmar Pedido' }).click();
    await expect(page.getByRole('heading', { name: 'Pagar' })).toBeVisible();
    await expect(page.getByText('Pago con Tarjeta')).toBeVisible();
    await expect(page.getByText('Efectivo en mostrador')).toBeVisible();
    await page.getByRole('button', { name: 'Pagar ahora' }).click();
    await expect(page.getByRole('heading', { name: 'Pedido Realizado Correctamente' })).toBeVisible();
    await expect(page.locator('#quiosco-toasts').getByText('Pedido Realizado Correctamente')).toBeVisible();

    // 2. COCINA: inicia sesión y marca la orden completada (polling 1 s).
    await page.goto('/login');
    await page.getByLabel('Correo').fill('cocina@quiosco.local');
    await page.getByLabel('Contraseña').fill('cocina123456');
    await page.getByRole('button', { name: 'Ingresar' }).click();
    await expect(page).toHaveURL(/\/admin\/orders/);
    const card = page.locator('.bg-white.p-5.shadow').filter({ hasText: `Cliente: ${clientName}` });
    const completeButton = card.getByRole('button', { name: 'Marcar Orden Completada' }).first();
    await expect(completeButton).toBeVisible();
    await completeButton.click();
    await expect(card).toHaveCount(0);

    const api = await request.get('/orders/api');
    expect(api.ok()).toBeTruthy();
    const ready: ReadyOrder[] = await api.json();
    const order = ready.find((item) => item.name === clientName);
    expect(order, 'orden lista para el cliente E2E').toBeTruthy();
    const prefix = order!.ticketNumber.slice(0, 5);
    const digits = order!.ticketNumber.slice(5);

    // 3. PÚBLICO: /orders muestra el ticket con los últimos tres dígitos destacados.
    await page.goto('/orders');
    await expect(page.getByRole('heading', { name: 'Ordenes Listas' })).toBeVisible();
    const boardCard = page.locator('.space-y-5.rounded-lg.bg-white').filter({ hasText: `Cliente: ${clientName}` });
    await expect(boardCard.getByText(`Ticket #${prefix}`)).toBeVisible();
    await expect(boardCard.getByText(digits, { exact: true })).toBeVisible();

    // 4. COCINA: registra la entrega desde /admin/orders/history.
    await page.goto('/admin/orders/history');
    const row = page.locator('tr', { hasText: clientName });
    await expect(row.getByRole('button', { name: 'Marcar Orden Entregada' })).toBeVisible();
    await row.getByRole('button', { name: 'Marcar Orden Entregada' }).click();
    await expect(row.getByText('Entregada', { exact: true })).toBeVisible();
    await expect(row.getByRole('button', { name: 'Marcar Orden Entregada' })).toHaveCount(0);

    // 5. PÚBLICO: el ticket desaparece del tablero en el siguiente latido.
    await page.goto('/orders');
    await expect(
        page.locator('.space-y-5.rounded-lg.bg-white').filter({ hasText: `Cliente: ${clientName}` }),
    ).toHaveCount(0);
});
