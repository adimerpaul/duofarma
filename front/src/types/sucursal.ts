// Contrato con la API: /api/sucursales
export interface Sucursal {
  id: number;
  nombre: string;
  direccion: string | null;
  telefono: string | null;
  activo: boolean;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
  usuarios: number; // usuarios asignados
}
