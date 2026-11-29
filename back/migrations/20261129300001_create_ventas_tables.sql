-- Cabecera de la venta
CREATE TABLE IF NOT EXISTS ventas (
    id              BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    usuario_id      BIGINT UNSIGNED NOT NULL,                -- quién vendió
    cliente         VARCHAR(150) NOT NULL DEFAULT 'S/N',
    fecha           DATE NOT NULL,                           -- día local de la venta
    total           DECIMAL(12,2) NOT NULL DEFAULT 0,
    tipo_pago       VARCHAR(10)  NOT NULL DEFAULT 'EFECTIVO', -- EFECTIVO | QR | MIXTO
    monto_efectivo  DECIMAL(12,2) NOT NULL DEFAULT 0,
    monto_qr        DECIMAL(12,2) NOT NULL DEFAULT 0,
    estado          VARCHAR(20)  NOT NULL DEFAULT 'ACTIVO',  -- ACTIVO | ANULADO
    created_at      DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at      DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (usuario_id) REFERENCES usuarios(id),
    INDEX idx_ventas_fecha (fecha)
);

-- Cada renglón descuenta de UN lote (detalle_compras). Si un producto se
-- vende de varios lotes, se guarda un renglón por lote.
CREATE TABLE IF NOT EXISTS detalle_ventas (
    id                 BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    venta_id           BIGINT UNSIGNED NOT NULL,
    producto_id        BIGINT UNSIGNED NOT NULL,
    detalle_compra_id  BIGINT UNSIGNED NOT NULL,             -- lote del que salió
    cantidad           INT NOT NULL,
    precio_venta       DECIMAL(10,2) NOT NULL,
    precio_compra      DECIMAL(10,2) NOT NULL,               -- costo del lote (para ganancia)
    subtotal           DECIMAL(12,2) NOT NULL,               -- cantidad * precio_venta
    created_at         DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (venta_id)          REFERENCES ventas(id) ON DELETE CASCADE,
    FOREIGN KEY (producto_id)       REFERENCES productos(id),
    FOREIGN KEY (detalle_compra_id) REFERENCES detalle_compras(id),
    INDEX idx_detalle_ventas_producto (producto_id)
);

INSERT IGNORE INTO permisos (nombre, modulo, descripcion) VALUES
    ('Ver Ventas',    'Ventas', 'Ver el historial de ventas y su detalle.'),
    ('Crear Ventas',  'Ventas', 'Registrar ventas (descuentan stock).'),
    ('Anular Ventas', 'Ventas', 'Anular ventas (el stock vuelve a los lotes).');
