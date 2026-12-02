-- La sesión dura hasta que el usuario cierre sesión (el logout borra el token).
-- expires_at NULL = no vence. Las sesiones que siguen vigentes pasan a no vencer.
ALTER TABLE personal_access_tokens MODIFY expires_at DATETIME NULL;

UPDATE personal_access_tokens SET expires_at = NULL WHERE expires_at > NOW();
