-- Permite vender aunque no haya stock: lo que no alcanza de los lotes se guarda
-- en un renglón sin lote (detalle_compra_id NULL) y el stock del producto queda negativo.
ALTER TABLE detalle_ventas MODIFY detalle_compra_id BIGINT UNSIGNED NULL;
