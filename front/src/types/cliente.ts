// Contrato con la API: /api/clientes

export interface Cliente {
  id: number;
  nombre: string;
  ci_nit: string | null;
  telefono: string | null;
  email: string | null;
  direccion: string | null;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
  // Calculados de las ventas activas
  ventas: number;
  total_vendido: number;
}
