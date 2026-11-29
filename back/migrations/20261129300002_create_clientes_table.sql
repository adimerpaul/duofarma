-- Clientes de la farmacia
CREATE TABLE IF NOT EXISTS clientes (
    id          BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    nombre      VARCHAR(150) NOT NULL,
    ci_nit      VARCHAR(30)  NULL,
    telefono    VARCHAR(50)  NULL,
    email       VARCHAR(150) NULL,
    direccion   VARCHAR(255) NULL,
    created_at  DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at  DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    deleted_at  DATETIME NULL,
    INDEX idx_clientes_nombre (nombre),
    INDEX idx_clientes_ci_nit (ci_nit)
);

-- La venta apunta al cliente (NULL = S/N). La columna "cliente" se queda
-- como copia del nombre al momento de la venta.
ALTER TABLE ventas
    ADD COLUMN cliente_id BIGINT UNSIGNED NULL AFTER usuario_id,
    ADD CONSTRAINT fk_ventas_cliente FOREIGN KEY (cliente_id) REFERENCES clientes(id);

INSERT IGNORE INTO permisos (nombre, modulo, descripcion) VALUES
    ('Ver Clientes',      'Clientes', 'Ver la lista de clientes.'),
    ('Crear Clientes',    'Clientes', 'Registrar clientes nuevos.'),
    ('Editar Clientes',   'Clientes', 'Editar los datos de los clientes.'),
    ('Eliminar Clientes', 'Clientes', 'Eliminar clientes y restaurar los eliminados.');
