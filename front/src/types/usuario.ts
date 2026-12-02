import type { SucursalCorta } from './sucursal';

// Usuario tal como lo devuelve la API. No hay roles: cada usuario
// puede hacer solo lo que le permiten sus permisos.
export interface Usuario {
  id: number;
  nombre: string;
  username: string;
  email: string | null;
  celular: string | null;
  ci: string | null;
  sucursal_id: number | null; // sucursal donde trabaja
  avatar: string | null;
  bloqueado: boolean;
  debe_cambiar_password: boolean;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
}

// Usuario logueado (/me y /login): incluye los nombres de sus permisos
export interface UsuarioSesion extends Usuario {
  sucursal: string | null; // nombre de su sucursal
  sucursales?: SucursalCorta[]; // sucursales en las que trabaja (menú por sucursal)
  permisos: string[];
}

// Fila de la tabla de usuarios
export interface UsuarioFila extends Usuario {
  permisos_count: number;
  todos_los_permisos: boolean;
}

export interface Permiso {
  id: number;
  nombre: string;
  modulo: string;
  descripcion: string | null;
  orden: number;
}
