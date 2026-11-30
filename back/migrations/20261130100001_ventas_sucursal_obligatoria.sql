-- Toda venta / ingreso / egreso pertenece a una sucursal.
-- 1) Las que quedaron sin sucursal (p. ej. hechas con un servidor sin actualizar)
--    pasan a la sucursal de quien las registró.
UPDATE ventas v
JOIN usuarios u ON u.id = v.usuario_id
SET v.sucursal_id = u.sucursal_id
WHERE v.sucursal_id IS NULL AND u.sucursal_id IS NOT NULL;

-- 2) Respaldo en la base: si alguna vez llega una venta sin sucursal,
--    se le pone la del usuario que la registra.
DROP TRIGGER IF EXISTS ventas_sucursal_por_defecto;
CREATE TRIGGER ventas_sucursal_por_defecto
BEFORE INSERT ON ventas
FOR EACH ROW
SET NEW.sucursal_id = COALESCE(
    NEW.sucursal_id,
    (SELECT u.sucursal_id FROM usuarios u WHERE u.id = NEW.usuario_id)
);
