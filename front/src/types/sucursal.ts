// Contrato con la API: /api/sucursales
export interface Sucursal {
  id: number;
  nombre: string;
  direccion: string | null;
  telefono: string | null;
  color: string | null; // #RRGGBB (se ve en el menú y al vender)
  activo: boolean;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
  usuarios: number; // usuarios asignados
}

// Id y nombre: las sucursales en las que trabaja el usuario (vienen en /me)
export interface SucursalCorta {
  id: number;
  nombre: string;
  color?: string | null;
}
