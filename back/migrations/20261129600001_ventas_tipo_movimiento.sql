-- La tabla ventas también guarda ingresos y egresos de caja (sin productos):
--   VENTA   -> venta de productos (con detalle_ventas)
--   INGRESO -> entrada de dinero que no es venta de productos (ej. venta de cartones)
--   EGRESO  -> salida de dinero (ej. pago de un servicio)
ALTER TABLE ventas
    ADD COLUMN tipo     VARCHAR(10)  NOT NULL DEFAULT 'VENTA' AFTER id,
    ADD COLUMN concepto VARCHAR(255) NULL AFTER cliente,
    ADD INDEX idx_ventas_tipo_fecha (tipo, fecha);
