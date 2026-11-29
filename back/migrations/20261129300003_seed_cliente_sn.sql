-- Cliente por defecto para ventas sin datos (CI/NIT 0)
INSERT INTO clientes (nombre, ci_nit)
SELECT 'S/N', '0'
WHERE NOT EXISTS (SELECT 1 FROM clientes WHERE ci_nit = '0');

-- Las ventas que se hicieron sin cliente pasan a S/N
UPDATE ventas
SET cliente_id = (SELECT id FROM clientes WHERE ci_nit = '0' ORDER BY id LIMIT 1)
WHERE cliente_id IS NULL;
