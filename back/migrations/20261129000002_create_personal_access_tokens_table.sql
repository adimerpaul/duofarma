-- Como la tabla personal_access_tokens de Laravel Sanctum
CREATE TABLE IF NOT EXISTS personal_access_tokens (
    id            BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    usuario_id    BIGINT UNSIGNED NOT NULL,
    nombre        VARCHAR(100) NOT NULL,          -- dispositivo: "web", "celular"...
    token         CHAR(64) NOT NULL UNIQUE,       -- hash SHA-256 (nunca el token real)
    last_used_at  DATETIME NULL,
    expires_at    DATETIME NOT NULL,
    created_at    DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (usuario_id) REFERENCES usuarios(id) ON DELETE CASCADE
);
