// Sucursal en la que se está trabajando: viene en la URL (?sucursal=2, desde el
// menú, que tiene una sección por sucursal). Sin ella, la del usuario.
// Inventario, compras, ventas y vencimientos se muestran y registran en ella.
import { computed } from 'vue';
import { useRoute } from 'vue-router';
import { useAuthStore } from '@/stores/auth';
import type { SucursalCorta } from '@/types/sucursal';

// Sucursales del usuario (si el /me guardado es viejo, al menos la suya)
export function sucursalesDelUsuario(): SucursalCorta[] {
  const auth = useAuthStore();
  const u = auth.user;
  if (u?.sucursales?.length) return u.sucursales;
  return u?.sucursal_id ? [{ id: u.sucursal_id, nombre: u.sucursal ?? 'Mi sucursal' }] : [];
}

// Cada sucursal tiene su color (se elige en Sucursales) para que se note en
// cuál se está trabajando. Si no tiene, uno automático según su id.
export const COLORES = [
  '#1565C0', // azul
  '#2E7D32', // verde
  '#E65100', // naranja
  '#6A1B9A', // morado
  '#00838F', // turquesa
  '#C62828', // rojo
  '#4E342E', // café
  '#283593', // índigo
];

export function colorAutomatico(id: number | null | undefined): string {
  if (!id || id < 1) return '#757575';
  return COLORES[(id - 1) % COLORES.length]!;
}

export function colorSucursal(id: number | null | undefined): string {
  const elegido = sucursalesDelUsuario().find((s) => s.id === id)?.color;
  return elegido || colorAutomatico(id);
}

export function useSucursal() {
  const route = useRoute();
  const auth = useAuthStore();

  const id = computed<number>(() => {
    const pedida = Number(route.query.sucursal);
    return pedida > 0 ? pedida : (auth.user?.sucursal_id ?? 0);
  });

  const nombre = computed(
    () =>
      sucursalesDelUsuario().find((s) => s.id === id.value)?.nombre ??
      auth.user?.sucursal ??
      'Sin sucursal',
  );

  // Para mandar a la API: sin sucursal, el back usa la del usuario
  const params = computed(() => (id.value ? { sucursal_id: id.value } : {}));

  // Para enlaces internos que deben seguir en la misma sucursal
  const query = computed(() => (id.value ? { sucursal: String(id.value) } : {}));

  const color = computed(() => colorSucursal(id.value));

  return { id, nombre, color, params, query };
}
