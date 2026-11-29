-- Catálogo de permisos (como spatie/laravel-permission)
CREATE TABLE IF NOT EXISTS permisos (
    id           BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    nombre       VARCHAR(100) NOT NULL UNIQUE,
    modulo       VARCHAR(60)  NOT NULL,          -- para agruparlos en pantalla
    descripcion  VARCHAR(255) NULL               -- qué habilita (se muestra como ayuda)
);

-- Permisos asignados a cada usuario
CREATE TABLE IF NOT EXISTS usuario_permiso (
    usuario_id  BIGINT UNSIGNED NOT NULL,
    permiso_id  BIGINT UNSIGNED NOT NULL,
    PRIMARY KEY (usuario_id, permiso_id),
    FOREIGN KEY (usuario_id) REFERENCES usuarios(id) ON DELETE CASCADE,
    FOREIGN KEY (permiso_id) REFERENCES permisos(id) ON DELETE CASCADE
);

-- Los ADMIN tienen todos los permisos sin necesidad de asignarlos.
-- Cada módulo nuevo agrega sus permisos en su propia migración.
INSERT IGNORE INTO permisos (nombre, modulo, descripcion) VALUES
    ('Ver Usuarios',       'Usuarios',  'Entrar a la pantalla de usuarios y ver la lista.'),
    ('Crear Usuarios',     'Usuarios',  'Registrar usuarios nuevos.'),
    ('Editar Usuarios',    'Usuarios',  'Editar datos y foto, restablecer contraseña, bloquear y desbloquear.'),
    ('Eliminar Usuarios',  'Usuarios',  'Eliminar usuarios y restaurar los eliminados.'),
    ('Gestionar Permisos', 'Usuarios',  'Asignar o quitar permisos a los usuarios.'),
    ('Ver Auditoria',      'Auditoría', 'Ver el historial de acciones realizadas en el sistema.');
