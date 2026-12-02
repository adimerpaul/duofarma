-- Inventario por sucursal: cada compra (y sus lotes = stock) pertenece a una sucursal.
-- El stock de una sucursal sale solo de sus compras y sus ventas descuentan solo de ellas.
ALTER TABLE compras
    ADD COLUMN sucursal_id BIGINT UNSIGNED NULL AFTER usuario_id,
    ADD CONSTRAINT fk_compras_sucursal FOREIGN KEY (sucursal_id) REFERENCES sucursales(id),
    ADD INDEX idx_compras_sucursal_fecha (sucursal_id, fecha);

-- Las compras que ya existen pasan a la sucursal de quien las registró
-- (o a la primera sucursal, CASA MATRIZ, si ese usuario no tiene)
UPDATE compras c
LEFT JOIN usuarios u ON u.id = c.usuario_id
SET c.sucursal_id = COALESCE(u.sucursal_id, (SELECT MIN(s.id) FROM sucursales s))
WHERE c.sucursal_id IS NULL;

ALTER TABLE compras MODIFY sucursal_id BIGINT UNSIGNED NOT NULL;
