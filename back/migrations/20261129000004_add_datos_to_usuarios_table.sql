-- Datos personales, foto y estado de los usuarios
ALTER TABLE usuarios
    ADD COLUMN celular               VARCHAR(30)  NULL AFTER email,
    ADD COLUMN ci                    VARCHAR(30)  NULL AFTER celular,
    ADD COLUMN avatar                VARCHAR(255) NULL AFTER ci,                  -- archivo en uploads/avatars
    ADD COLUMN bloqueado             BOOLEAN NOT NULL DEFAULT FALSE AFTER rol,    -- no puede iniciar sesión
    ADD COLUMN debe_cambiar_password BOOLEAN NOT NULL DEFAULT FALSE AFTER bloqueado;
