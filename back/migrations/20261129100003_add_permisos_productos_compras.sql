INSERT IGNORE INTO permisos (nombre, modulo, descripcion) VALUES
    ('Ver Productos',      'Productos', 'Ver la lista de productos con su stock.'),
    ('Crear Productos',    'Productos', 'Registrar productos nuevos.'),
    ('Editar Productos',   'Productos', 'Editar datos, precios y foto de los productos.'),
    ('Eliminar Productos', 'Productos', 'Eliminar productos y restaurar los eliminados.'),
    ('Ver Compras',        'Compras',   'Ver el historial de compras y su detalle.'),
    ('Crear Compras',      'Compras',   'Registrar compras (ingresan stock).'),
    ('Anular Compras',     'Compras',   'Anular compras cuyo stock aún no se vendió.');
