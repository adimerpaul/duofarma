-- Catálogo de productos. NO guarda la cantidad: el stock sale de las compras
-- (detalle_compras.cantidad - detalle_compras.cantidad_vendida).
CREATE TABLE IF NOT EXISTS productos (
    id                  BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    codigo              VARCHAR(100) NULL,                   -- código de barras
    nombre              VARCHAR(255) NOT NULL,
    nombre_comun        VARCHAR(255) NULL,                   -- genérico / principio activo
    composicion         VARCHAR(255) NULL,
    marca               VARCHAR(150) NULL,
    distribuidora       VARCHAR(150) NULL,
    unidad              VARCHAR(50)  NOT NULL DEFAULT 'UNIDAD',
    registro_sanitario  VARCHAR(100) NULL,
    pais_origen         VARCHAR(100) NULL,
    descripcion         TEXT NULL,
    imagen              VARCHAR(255) NULL,                   -- archivo en uploads/productos
    precio_compra       DECIMAL(10,2) NOT NULL DEFAULT 0,    -- se actualiza con la última compra
    precio_venta        DECIMAL(10,2) NOT NULL DEFAULT 0,
    activo              BOOLEAN NOT NULL DEFAULT TRUE,
    created_at          DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at          DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    deleted_at          DATETIME NULL,                       -- soft delete
    INDEX idx_productos_nombre (nombre),
    INDEX idx_productos_codigo (codigo)
);
