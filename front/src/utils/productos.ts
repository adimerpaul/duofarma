// URL base del back sin "/api" (para las fotos)
const BASE_BACK = import.meta.env.VITE_API_BACK.replace(/\/api\/?$/, '');

export function imagenProductoUrl(archivo: string | null | undefined): string | null {
  return archivo ? `${BASE_BACK}/img/productos/${encodeURIComponent(archivo)}` : null;
}

export function bs(valor: number | null | undefined): string {
  return (
    'Bs ' +
    (valor ?? 0).toLocaleString('es-BO', { minimumFractionDigits: 2, maximumFractionDigits: 2 })
  );
}

// "2026-11-29" -> "29/11/2026" (sin pasar por Date para no correr el día por la zona)
export function fecha(valor: string | null | undefined): string {
  if (!valor) return '';
  const [a, m, d] = valor.slice(0, 10).split('-');
  return `${d}/${m}/${a}`;
}

export function hoyISO(): string {
  const h = new Date();
  const p = (n: number) => String(n).padStart(2, '0');
  return `${h.getFullYear()}-${p(h.getMonth() + 1)}-${p(h.getDate())}`;
}

// Ganancia por unidad y % sobre el costo
export function gananciaDe(compra: number, venta: number): number {
  return Math.round(((Number(venta) || 0) - (Number(compra) || 0)) * 100) / 100;
}

export function porcentajeDe(compra: number, venta: number): string {
  const c = Number(compra) || 0;
  if (c <= 0) return '—';
  return `${((((Number(venta) || 0) - c) / c) * 100).toFixed(1)}%`;
}
