// Contrato con la API: /api/productos y /api/compras

export interface Producto {
  id: number;
  codigo: string | null;
  nombre: string;
  nombre_comun: string | null;
  composicion: string | null;
  marca: string | null;
  distribuidora: string | null;
  unidad: string;
  registro_sanitario: string | null;
  pais_origen: string | null;
  descripcion: string | null;
  imagen: string | null;
  precio_compra: number;
  precio_venta: number;
  activo: boolean;
  created_at: string;
  updated_at: string;
  deleted_at: string | null;
  // Calculados de las compras (no se editan)
  cantidad_comprada: number;
  cantidad_vendida: number;
  stock: number;
}

export interface Paginado<T> {
  data: T[];
  total: number;
  pagina: number;
  por_pagina: number;
}

export interface Compra {
  id: number;
  usuario_id: number;
  usuario: string | null;
  sucursal_id: number; // sucursal a la que entró la mercadería
  sucursal: string | null;
  proveedor_id: number | null;
  proveedor: string | null;
  proveedor_nit: string | null;
  nro_factura: string | null;
  fecha: string;
  total: number;
  observacion: string | null;
  estado: 'ACTIVO' | 'ANULADO';
  items: number;
  created_at: string;
}

export interface DetalleCompra {
  id: number;
  compra_id: number;
  producto_id: number;
  producto: string;
  unidad: string;
  imagen: string | null;
  cantidad: number;
  cantidad_vendida: number;
  precio_compra: number;
  precio_venta: number;
  subtotal: number;
  lote: string | null;
  fecha_vencimiento: string | null;
}

export interface Proveedor {
  id: number;
  nombre: string;
  nit: string | null;
  telefono: string | null;
  email: string | null;
  direccion: string | null;
  contacto: string | null;
  activo: boolean;
  created_at: string;
  deleted_at: string | null;
  compras: number;
  total_comprado: number;
}

export interface LoteVencimiento {
  detalle_id: number;
  compra_id: number;
  fecha_compra: string;
  proveedor: string | null;
  producto_id: number;
  producto: string;
  unidad: string;
  imagen: string | null;
  lote: string | null;
  fecha_vencimiento: string;
  dias: number; // negativo = ya venció
  stock: number;
  precio_compra: number;
  precio_venta: number;
  valor: number;
}

// Historial de un producto (GET /api/productos/{id}/historial).
// compras / ventas vienen null si el usuario no tiene permiso para verlas.
export interface CompraDeProducto {
  detalle_id: number;
  compra_id: number;
  fecha: string;
  created_at: string;
  proveedor: string | null;
  nro_factura: string | null;
  usuario: string | null;
  sucursal: string | null;
  cantidad: number;
  cantidad_vendida: number;
  precio_compra: number;
  precio_venta: number;
  subtotal: number;
  lote: string | null;
  fecha_vencimiento: string | null;
  estado: 'ACTIVO' | 'ANULADO';
}

export interface VentaDeProducto {
  venta_id: number;
  fecha: string;
  created_at: string;
  cliente: string;
  usuario: string | null;
  sucursal: string | null;
  cantidad: number;
  precio_venta: number;
  subtotal: number;
  costo: number;
  estado: 'ACTIVO' | 'ANULADO';
}

export interface HistorialProducto {
  producto: Producto;
  compras: CompraDeProducto[] | null;
  ventas: VentaDeProducto[] | null;
}
