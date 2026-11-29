// Fuente única de verdad del menú y de qué permiso exige cada ruta.
// La usan el menú lateral (oculta enlaces) y el guard del router (bloquea la URL).
// Para un módulo nuevo: agregar su enlace al menú con el permiso que exige.

export interface MenuLink {
  titulo: string;
  icon: string;
  to: string;
  permiso?: string; // sin permiso -> visible para todos los logueados
}

export interface MenuSeccion {
  titulo: string;
  links: MenuLink[];
}

export const menu: MenuSeccion[] = [
  {
    titulo: 'Principal',
    links: [{ titulo: 'Inicio', icon: 'dashboard', to: '/' }],
  },
  {
    titulo: 'Ventas',
    links: [
      {
        titulo: 'Nueva venta',
        icon: 'point_of_sale',
        to: '/ventas/nueva',
        permiso: 'Crear Ventas',
      },
      { titulo: 'Ventas', icon: 'receipt_long', to: '/ventas', permiso: 'Ver Ventas' },
      { titulo: 'Clientes', icon: 'groups', to: '/clientes', permiso: 'Ver Clientes' },
    ],
  },
  {
    titulo: 'Inventario',
    links: [
      { titulo: 'Productos', icon: 'medication', to: '/productos', permiso: 'Ver Productos' },
      { titulo: 'Compras', icon: 'shopping_cart', to: '/compras', permiso: 'Ver Compras' },
      {
        titulo: 'Por vencer',
        icon: 'hourglass_bottom',
        to: '/vencimientos/por-vencer',
        permiso: 'Ver Vencimientos',
      },
      {
        titulo: 'Vencidos',
        icon: 'event_busy',
        to: '/vencimientos/vencidos',
        permiso: 'Ver Vencimientos',
      },
      {
        titulo: 'Proveedores',
        icon: 'local_shipping',
        to: '/proveedores',
        permiso: 'Ver Proveedores',
      },
    ],
  },
  {
    titulo: 'Administración',
    links: [
      { titulo: 'Usuarios', icon: 'manage_accounts', to: '/usuarios', permiso: 'Ver Usuarios' },
      { titulo: 'Sucursales', icon: 'store', to: '/sucursales', permiso: 'Ver Sucursales' },
    ],
  },
];

// Rutas que no están en el menú pero también exigen permiso
const rutasExtra: { path: string; permiso: string }[] = [
  { path: '/compras/nueva', permiso: 'Crear Compras' },
];

const rutasConPermiso = [
  ...menu.flatMap((s) =>
    s.links.filter((l) => l.permiso).map((l) => ({ path: l.to, permiso: l.permiso! })),
  ),
  ...rutasExtra,
];

// Permiso que exige una ruta (null = cualquier usuario logueado). La más específica gana.
export function permisoParaRuta(path: string): string | null {
  const limpia = path.replace(/\/+$/, '') || '/';
  const coincidencia = rutasConPermiso
    .filter((r) => r.path !== '/' && (limpia === r.path || limpia.startsWith(r.path + '/')))
    .sort((a, b) => b.path.length - a.path.length)[0];
  return coincidencia?.permiso ?? null;
}
