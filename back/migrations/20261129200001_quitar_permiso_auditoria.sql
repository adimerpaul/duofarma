-- La auditoría ya no tiene pantalla: la revisa solo el administrador de la base de datos
DELETE FROM permisos WHERE nombre = 'Ver Auditoria';
