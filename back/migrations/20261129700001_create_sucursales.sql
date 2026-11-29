-- Sucursales de la farmacia. Cada usuario trabaja en una y cada venta pertenece a una.
CREATE TABLE IF NOT EXISTS sucursales (
    id          BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    nombre      VARCHAR(100) NOT NULL,
    direccion   VARCHAR(255) NULL,
    telefono    VARCHAR(50)  NULL,
    activo      BOOLEAN NOT NULL DEFAULT TRUE,
    created_at  DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at  DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    deleted_at  DATETIME NULL
);

-- Sucursal por defecto: a ella pasan los usuarios y ventas que ya existen
INSERT INTO sucursales (nombre)
SELECT 'CASA MATRIZ' FROM DUAL WHERE NOT EXISTS (SELECT 1 FROM sucursales);

ALTER TABLE usuarios
    ADD COLUMN sucursal_id BIGINT UNSIGNED NULL AFTER ci,
    ADD CONSTRAINT fk_usuarios_sucursal FOREIGN KEY (sucursal_id) REFERENCES sucursales(id);

ALTER TABLE ventas
    ADD COLUMN sucursal_id BIGINT UNSIGNED NULL AFTER usuario_id,
    ADD CONSTRAINT fk_ventas_sucursal FOREIGN KEY (sucursal_id) REFERENCES sucursales(id),
    ADD INDEX idx_ventas_sucursal_fecha (sucursal_id, fecha);

UPDATE usuarios SET sucursal_id = (SELECT MIN(id) FROM sucursales) WHERE sucursal_id IS NULL;
UPDATE ventas   SET sucursal_id = (SELECT MIN(id) FROM sucursales) WHERE sucursal_id IS NULL;
