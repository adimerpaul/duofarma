-- Proveedores (laboratorios, distribuidoras, droguerías)
CREATE TABLE IF NOT EXISTS proveedores (
    id          BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    nombre      VARCHAR(150) NOT NULL,
    nit         VARCHAR(30)  NULL,
    telefono    VARCHAR(50)  NULL,
    email       VARCHAR(150) NULL,
    direccion   VARCHAR(255) NULL,
    contacto    VARCHAR(150) NULL,               -- persona de contacto / vendedor
    activo      BOOLEAN NOT NULL DEFAULT TRUE,
    created_at  DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at  DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    deleted_at  DATETIME NULL,
    INDEX idx_proveedores_nombre (nombre)
);

-- La compra ahora apunta al proveedor (antes era texto libre)
ALTER TABLE compras
    DROP COLUMN proveedor,
    ADD COLUMN proveedor_id BIGINT UNSIGNED NULL AFTER usuario_id,
    ADD CONSTRAINT fk_compras_proveedor FOREIGN KEY (proveedor_id) REFERENCES proveedores(id);

INSERT IGNORE INTO permisos (nombre, modulo, descripcion) VALUES
    ('Ver Proveedores',      'Proveedores', 'Ver la lista de proveedores.'),
    ('Crear Proveedores',    'Proveedores', 'Registrar proveedores nuevos.'),
    ('Editar Proveedores',   'Proveedores', 'Editar los datos de los proveedores.'),
    ('Eliminar Proveedores', 'Proveedores', 'Eliminar proveedores y restaurar los eliminados.');
