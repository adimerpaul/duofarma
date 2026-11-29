-- Importa el catálogo de productos desde la base "santidad" (mismo servidor MySQL).
-- NO importa cantidades: en DuoFarma el stock sale de las compras.
-- Conserva los mismos ids. Solo se ejecuta si la tabla productos está vacía.
INSERT INTO duofarma.productos
    (id, codigo, nombre, nombre_comun, composicion, marca, distribuidora, unidad,
     registro_sanitario, pais_origen, descripcion, imagen, precio_compra, precio_venta,
     activo, created_at, updated_at)
SELECT p.id,
       LEFT(NULLIF(TRIM(p.barra), ''), 100),
       UPPER(TRIM(COALESCE(NULLIF(TRIM(p.nombre), ''), CONCAT('PRODUCTO ', p.id)))),
       NULLIF(TRIM(p.nombreComun), ''),
       NULLIF(TRIM(p.composicion), ''),
       LEFT(NULLIF(TRIM(p.marca), ''), 150),
       LEFT(NULLIF(TRIM(p.distribuidora), ''), 150),
       LEFT(UPPER(COALESCE(NULLIF(TRIM(p.unidad), ''), 'UNIDAD')), 50),
       LEFT(NULLIF(TRIM(p.registroSanitario), ''), 100),
       LEFT(NULLIF(TRIM(p.paisOrigen), ''), 100),
       NULLIF(TRIM(p.descripcion), ''),
       NULLIF(NULLIF(TRIM(p.imagen), ''), 'productDefault.jpg'),
       GREATEST(COALESCE(p.costo, 0), 0),
       GREATEST(COALESCE(p.precio, 0), 0),
       p.activo = 'ACTIVO',
       COALESCE(p.created_at, NOW()),
       COALESCE(p.updated_at, NOW())
FROM santidad.products p
WHERE NOT EXISTS (SELECT 1 FROM duofarma.productos);
