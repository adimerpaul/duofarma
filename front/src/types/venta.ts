// Contrato con la API: /api/ventas

export type TipoPago = 'EFECTIVO' | 'QR' | 'MIXTO';

// VENTA = venta de productos · INGRESO / EGRESO = movimiento de caja sin productos
export type TipoMovimiento = 'VENTA' | 'INGRESO' | 'EGRESO';

export interface Venta {
  id: number;
  tipo: TipoMovimiento;
  usuario_id: number;
  usuario: string | null;
  sucursal_id: number | null; // sucursal donde se registró
  sucursal: string | null;
  cliente_id: number | null; // null = S/N
  cliente: string; // en ingresos/egresos: de quién se recibe o a quién se paga
  concepto: string | null; // solo ingresos/egresos
  cliente_ci_nit: string | null;
  fecha: string;
  total: number;
  tipo_pago: TipoPago;
  monto_efectivo: number;
  monto_qr: number;
  estado: 'ACTIVO' | 'ANULADO';
  items: number;
  created_at: string;
}

// Un renglón por lote del que salió el producto
export interface DetalleVenta {
  id: number;
  venta_id: number;
  producto_id: number;
  producto: string;
  unidad: string;
  imagen: string | null;
  detalle_compra_id: number | null; // null = vendido sin stock
  lote: string | null;
  fecha_vencimiento: string | null;
  cantidad: number;
  precio_venta: number;
  precio_compra: number;
  subtotal: number;
}
