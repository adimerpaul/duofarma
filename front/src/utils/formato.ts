// URL base del back sin "/api" (para las fotos)
const BASE_BACK = import.meta.env.VITE_API_BACK.replace(/\/api\/?$/, '');

export function avatarUrl(archivo: string | null | undefined): string | null {
  return archivo ? `${BASE_BACK}/avatars/${archivo}` : null;
}

// La API guarda las fechas en UTC sin zona ("2026-11-29T13:04:51")
function aFecha(valor: string): Date {
  return new Date(/[zZ]|[+-]\d\d:\d\d$/.test(valor) ? valor : valor + 'Z');
}

export function fechaHora(valor: string | null | undefined): string {
  if (!valor) return '';
  return aFecha(valor).toLocaleString('es-BO', {
    day: '2-digit',
    month: 'short',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}

export function iniciales(nombre: string | null | undefined): string {
  return (nombre ?? '')
    .split(' ')
    .filter(Boolean)
    .slice(0, 2)
    .map((p) => p[0])
    .join('')
    .toUpperCase();
}

// Color estable por nombre, en tonos de la marca
const PALETA = ['#c2527f', '#9b3f63', '#b5658a', '#7d3150', '#d07a9c', '#8c4a6b'];
export function colorPorNombre(nombre: string | null | undefined): string {
  let h = 0;
  for (const c of (nombre ?? '').toUpperCase()) h = c.charCodeAt(0) + ((h << 5) - h);
  return PALETA[Math.abs(h) % PALETA.length]!;
}
