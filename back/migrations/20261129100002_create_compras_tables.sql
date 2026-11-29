-- Cabecera de la compra
CREATE TABLE IF NOT EXISTS compras (
    id           BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    usuario_id   BIGINT UNSIGNED NOT NULL,                -- quién registró la compra
    proveedor    VARCHAR(150) NULL,
    nro_factura  VARCHAR(50)  NULL,
    fecha        DATE NOT NULL,
    total        DECIMAL(12,2) NOT NULL DEFAULT 0,
    observacion  VARCHAR(255) NULL,
    estado       VARCHAR(20)  NOT NULL DEFAULT 'ACTIVO',  -- ACTIVO | ANULADO
    created_at   DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at   DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (usuario_id) REFERENCES usuarios(id),
    INDEX idx_compras_fecha (fecha)
);

-- Cada renglón de la compra es un lote: de aquí sale el stock
CREATE TABLE IF NOT EXISTS detalle_compras (
    id                 BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    compra_id          BIGINT UNSIGNED NOT NULL,
    producto_id        BIGINT UNSIGNED NOT NULL,
    cantidad           INT NOT NULL,                      -- cantidad comprada
    cantidad_vendida   INT NOT NULL DEFAULT 0,            -- lo que ya salió por ventas
    precio_compra      DECIMAL(10,2) NOT NULL,
    precio_venta       DECIMAL(10,2) NOT NULL,
    subtotal           DECIMAL(12,2) NOT NULL,            -- cantidad * precio_compra
    lote               VARCHAR(50) NULL,
    fecha_vencimiento  DATE NULL,
    created_at         DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (compra_id)   REFERENCES compras(id) ON DELETE CASCADE,
    FOREIGN KEY (producto_id) REFERENCES productos(id),
    INDEX idx_detalle_producto (producto_id)
);
