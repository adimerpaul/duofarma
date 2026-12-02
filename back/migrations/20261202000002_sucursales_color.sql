-- Color de cada sucursal (#RRGGBB): se ve en el menú, el encabezado y al vender
-- para saber en cuál se está trabajando. Se edita en Sucursales.
ALTER TABLE sucursales ADD COLUMN color VARCHAR(7) NULL AFTER telefono;

-- Las que ya existen se quedan con el color que ya tenían por su id
UPDATE sucursales
SET color = ELT(MOD(id - 1, 8) + 1,
                '#1565C0', '#2E7D32', '#E65100', '#6A1B9A',
                '#00838F', '#C62828', '#4E342E', '#283593')
WHERE color IS NULL;
