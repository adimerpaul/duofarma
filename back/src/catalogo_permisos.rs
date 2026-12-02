// Catálogo único de permisos del sistema, agrupados por módulo (como
// App\Support\Permisos de urme). El seeder lo sincroniza con la tabla
// `permisos` en cada arranque: nombre, módulo, descripción y orden.
//
// Para un módulo nuevo: agregar aquí su grupo y usar los nombres en
// yo.exigir(...) del back y en auth.can(...) del front.

pub type Permiso = (&'static str, &'static str); // (nombre, descripción)

pub const MODULOS: &[(&str, &[Permiso])] = &[
    (
        "Usuarios",
        &[
            (
                "Ver Usuarios",
                "Entrar al listado de usuarios y consultar sus datos de cuenta.",
            ),
            (
                "Crear Usuarios",
                "Registrar nuevas cuentas de acceso al sistema.",
            ),
            (
                "Editar Usuarios",
                "Modificar los datos y la foto de un usuario, restablecer su contraseña, bloquearlo y desbloquearlo.",
            ),
            (
                "Eliminar Usuarios",
                "Dar de baja cuentas de usuario y restaurar las eliminadas.",
            ),
            (
                "Gestionar Permisos",
                "Asignar o quitar permisos a los usuarios. Es el permiso más sensible del sistema.",
            ),
        ],
    ),
    (
        "Clientes",
        &[
            (
                "Ver Clientes",
                "Consultar el listado de clientes y sus datos.",
            ),
            (
                "Crear Clientes",
                "Registrar clientes nuevos (también desde la venta).",
            ),
            (
                "Editar Clientes",
                "Corregir o actualizar los datos de un cliente.",
            ),
            ("Eliminar Clientes", "Dar de baja clientes del registro."),
        ],
    ),
    (
        "Productos",
        &[
            (
                "Ver Productos",
                "Consultar el catálogo de productos, su stock y sus precios.",
            ),
            (
                "Crear Productos",
                "Registrar productos nuevos en el catálogo.",
            ),
            (
                "Editar Productos",
                "Modificar productos, sus precios y su foto.",
            ),
            ("Eliminar Productos", "Dar de baja productos del catálogo."),
        ],
    ),
    (
        "Proveedores",
        &[
            (
                "Ver Proveedores",
                "Consultar el listado de proveedores y laboratorios.",
            ),
            ("Crear Proveedores", "Registrar proveedores nuevos."),
            ("Editar Proveedores", "Modificar los datos de un proveedor."),
            ("Eliminar Proveedores", "Dar de baja proveedores."),
        ],
    ),
    (
        "Compras",
        &[
            (
                "Ver Compras",
                "Consultar las compras a proveedores y el detalle de cada una.",
            ),
            (
                "Crear Compras",
                "Registrar compras a proveedores e ingresar la mercadería al inventario.",
            ),
            (
                "Anular Compras",
                "Anular una compra y revertir su ingreso al inventario.",
            ),
            (
                "Ver Vencimientos",
                "Consultar los lotes por vencer y los vencidos que aún tienen stock.",
            ),
        ],
    ),
    (
        "Ventas",
        &[
            (
                "Ver Ventas",
                "Consultar el listado de ventas realizadas y su detalle.",
            ),
            ("Crear Ventas", "Registrar ventas y cobrarlas."),
            (
                "Anular Ventas",
                "Anular una venta (los productos vuelven al inventario) o un ingreso/egreso.",
            ),
            (
                "Registrar Ingresos",
                "Registrar entradas de dinero que no son venta de productos (ej. venta de cartones).",
            ),
            (
                "Registrar Egresos",
                "Registrar salidas de dinero de caja (ej. pago de servicios).",
            ),
            (
                "Ver Dashboard",
                "Ver el panel de inicio con los gráficos de ventas por sucursal, vendedor y hora.",
            ),
            (
                "Ver Ganancias",
                "Ver en el panel de inicio la ganancia de las ventas (precio de venta menos costo).",
            ),
        ],
    ),
    (
        "Sucursales",
        &[
            ("Ver Sucursales", "Consultar las sucursales de la farmacia."),
            ("Crear Sucursales", "Registrar sucursales nuevas."),
            (
                "Editar Sucursales",
                "Modificar los datos de una sucursal o desactivarla.",
            ),
            (
                "Eliminar Sucursales",
                "Dar de baja sucursales sin usuarios y restaurar las eliminadas.",
            ),
            (
                "Todas las Sucursales",
                "Ver y trabajar en todas las sucursales (inventario, compras, ventas y vencimientos). Sin este permiso solo en la sucursal propia.",
            ),
        ],
    ),
];
