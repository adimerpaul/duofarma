-- Sin roles: cada usuario tiene solo los permisos que se le asignan.

-- Orden en que se muestran los permisos (lo llena el seeder desde el catálogo)
ALTER TABLE permisos ADD COLUMN orden INT UNSIGNED NOT NULL DEFAULT 0;

-- Los que eran ADMIN pasan a tener todos los permisos
INSERT IGNORE INTO usuario_permiso (usuario_id, permiso_id)
SELECT u.id, p.id FROM usuarios u CROSS JOIN permisos p WHERE u.rol = 'ADMIN';

ALTER TABLE usuarios DROP COLUMN rol;
