// Reporte de productos en Excel con formato profesional.
// ExcelJS se carga solo al exportar (no pesa en el resto del sistema).
import type { Producto } from '@/types/producto';

const ROSA = 'FFC2527F';
const ROSA_OSCURO = 'FF7D3150';
const ROSA_CLARO = 'FFFDF3F7';
const BORDE = 'FFE7C8D6';
const VERDE = 'FF2E7D32';
const ROJO = 'FFC62828';
const GRIS = 'FF9E9E9E';
const MONEDA = '#,##0.00';

interface Opciones {
  verCompra: boolean;
  verVenta: boolean;
  // Columnas opcionales visibles en la tabla (sin esto salen las de siempre)
  extras?: string[];
  filtros: string; // descripción de los filtros aplicados
  usuario: string;
}

interface Columna {
  titulo: string;
  ancho: number;
  valor: (p: Producto) => string | number | null;
  formato?: string;
  alinear?: 'left' | 'center' | 'right';
  total?: 'suma' | 'conteo';
}

const r2 = (n: number) => Math.round(n * 100) / 100;

export async function exportarProductos(productos: Producto[], op: Opciones) {
  const { default: ExcelJS } = await import('exceljs');
  const libro = new ExcelJS.Workbook();
  libro.creator = 'Farmacia DúoFarma';
  libro.created = new Date();

  const conGanancia = op.verCompra && op.verVenta;
  const columnas: Columna[] = [
    { titulo: 'N°', ancho: 6, valor: () => null, alinear: 'center' },
    { titulo: 'Código', ancho: 14, valor: (p) => p.codigo ?? '' },
    { titulo: 'Producto', ancho: 44, valor: (p) => p.nombre },
    { titulo: 'Genérico', ancho: 26, valor: (p) => p.nombre_comun ?? '' },
    { titulo: 'Marca / laboratorio', ancho: 22, valor: (p) => p.marca ?? '' },
  ];
  const extra = (c: string) => op.extras?.includes(c) ?? false;
  if (extra('distribuidora'))
    columnas.push({ titulo: 'Distribuidora', ancho: 22, valor: (p) => p.distribuidora ?? '' });
  if (extra('composicion'))
    columnas.push({ titulo: 'Composición', ancho: 28, valor: (p) => p.composicion ?? '' });
  if (extra('registro_sanitario'))
    columnas.push({
      titulo: 'Registro sanitario',
      ancho: 18,
      valor: (p) => p.registro_sanitario ?? '',
    });
  if (extra('pais_origen'))
    columnas.push({ titulo: 'País de origen', ancho: 16, valor: (p) => p.pais_origen ?? '' });
  columnas.push({ titulo: 'Unidad', ancho: 14, valor: (p) => p.unidad });
  if (op.verCompra)
    columnas.push({
      titulo: 'P. compra',
      ancho: 11,
      valor: (p) => p.precio_compra,
      formato: MONEDA,
      alinear: 'right',
    });
  if (op.verVenta)
    columnas.push({
      titulo: 'P. venta',
      ancho: 11,
      valor: (p) => p.precio_venta,
      formato: MONEDA,
      alinear: 'right',
    });
  if (conGanancia) {
    columnas.push(
      {
        titulo: 'Ganancia',
        ancho: 11,
        valor: (p) => r2(p.precio_venta - p.precio_compra),
        formato: MONEDA,
        alinear: 'right',
      },
      {
        titulo: '% ganancia',
        ancho: 11,
        valor: (p) =>
          p.precio_compra > 0 ? (p.precio_venta - p.precio_compra) / p.precio_compra : null,
        formato: '0.0%',
        alinear: 'right',
      },
    );
  }
  columnas.push(
    {
      titulo: 'Comprado',
      ancho: 11,
      valor: (p) => p.cantidad_comprada,
      alinear: 'right',
      total: 'suma',
    },
    {
      titulo: 'Vendido',
      ancho: 10,
      valor: (p) => p.cantidad_vendida,
      alinear: 'right',
      total: 'suma',
    },
    { titulo: 'Stock', ancho: 9, valor: (p) => p.stock, alinear: 'right', total: 'suma' },
  );
  if (op.verCompra)
    columnas.push({
      titulo: 'Valor stock (costo)',
      ancho: 15,
      valor: (p) => r2(Math.max(p.stock, 0) * p.precio_compra),
      formato: MONEDA,
      alinear: 'right',
      total: 'suma',
    });
  if (op.verVenta)
    columnas.push({
      titulo: 'Valor stock (venta)',
      ancho: 15,
      valor: (p) => r2(Math.max(p.stock, 0) * p.precio_venta),
      formato: MONEDA,
      alinear: 'right',
      total: 'suma',
    });
  columnas.push({
    titulo: 'Estado',
    ancho: 10,
    valor: (p) => (p.deleted_at ? 'Eliminado' : p.activo ? 'Activo' : 'Inactivo'),
    alinear: 'center',
  });

  const n = columnas.length;
  const hoja = libro.addWorksheet('Productos', {
    views: [{ state: 'frozen', ySplit: 5, xSplit: 3 }],
    pageSetup: {
      orientation: 'landscape',
      paperSize: 9, // A4
      fitToPage: true,
      fitToWidth: 1,
      fitToHeight: 0,
      margins: { left: 0.4, right: 0.4, top: 0.5, bottom: 0.5, header: 0.2, footer: 0.2 },
      printTitlesRow: '5:5',
    },
    headerFooter: { oddFooter: '&L&8DúoFarma · Reporte de productos&R&8Página &P de &N' },
  });
  hoja.columns = columnas.map((c) => ({ width: c.ancho }));

  const borde = {
    top: { style: 'thin', color: { argb: BORDE } },
    left: { style: 'thin', color: { argb: BORDE } },
    bottom: { style: 'thin', color: { argb: BORDE } },
    right: { style: 'thin', color: { argb: BORDE } },
  } as const;

  // ── Encabezado del reporte ──
  hoja.mergeCells(1, 1, 1, n);
  const titulo = hoja.getCell(1, 1);
  titulo.value = 'FARMACIA DÚOFARMA — REPORTE DE PRODUCTOS';
  titulo.font = { bold: true, size: 15, color: { argb: 'FFFFFFFF' } };
  titulo.fill = { type: 'pattern', pattern: 'solid', fgColor: { argb: ROSA_OSCURO } };
  titulo.alignment = { vertical: 'middle', horizontal: 'left', indent: 1 };
  hoja.getRow(1).height = 28;

  const ahora = new Date().toLocaleString('es-BO', {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
  hoja.mergeCells(2, 1, 2, n);
  const sub = hoja.getCell(2, 1);
  sub.value = `Generado el ${ahora} por ${op.usuario} · ${productos.length} productos`;
  sub.font = { size: 10, color: { argb: ROSA_OSCURO } };
  sub.alignment = { indent: 1 };

  hoja.mergeCells(3, 1, 3, n);
  const filtros = hoja.getCell(3, 1);
  filtros.value = `Filtros: ${op.filtros}`;
  filtros.font = { size: 10, italic: true, color: { argb: 'FF555555' } };
  filtros.alignment = { indent: 1 };

  // ── Títulos de columna (fila 5) ──
  const filaTitulos = hoja.getRow(5);
  columnas.forEach((c, i) => {
    const celda = filaTitulos.getCell(i + 1);
    celda.value = c.titulo;
    celda.font = { bold: true, color: { argb: 'FFFFFFFF' }, size: 10 };
    celda.fill = { type: 'pattern', pattern: 'solid', fgColor: { argb: ROSA } };
    celda.alignment = {
      vertical: 'middle',
      horizontal: c.alinear === 'right' ? 'right' : c.alinear === 'center' ? 'center' : 'left',
      wrapText: true,
    };
    celda.border = borde;
  });
  filaTitulos.height = 30;

  // ── Datos ──
  const iGanancia = columnas.findIndex((c) => c.titulo === 'Ganancia');
  const iPorcentaje = columnas.findIndex((c) => c.titulo === '% ganancia');
  const iStock = columnas.findIndex((c) => c.titulo === 'Stock');
  const iEstado = columnas.length - 1;

  productos.forEach((p, f) => {
    const fila = hoja.getRow(6 + f);
    columnas.forEach((c, i) => {
      const celda = fila.getCell(i + 1);
      celda.value = i === 0 ? f + 1 : c.valor(p);
      if (c.formato) celda.numFmt = c.formato;
      celda.alignment = { vertical: 'middle', horizontal: c.alinear ?? 'left' };
      celda.font = { size: 10 };
      celda.border = borde;
      if (f % 2 === 1) {
        celda.fill = { type: 'pattern', pattern: 'solid', fgColor: { argb: ROSA_CLARO } };
      }
    });
    fila.getCell(3).font = { size: 10, bold: true };
    // Colores que ayudan a leer: ganancia, stock y estado
    const ganancia = p.precio_venta - p.precio_compra;
    const color = ganancia > 0 ? VERDE : ganancia < 0 ? ROJO : GRIS;
    if (iGanancia >= 0) fila.getCell(iGanancia + 1).font = { size: 10, color: { argb: color } };
    if (iPorcentaje >= 0)
      fila.getCell(iPorcentaje + 1).font = { size: 10, bold: true, color: { argb: color } };
    fila.getCell(iStock + 1).font = {
      size: 10,
      bold: true,
      color: { argb: p.stock > 0 ? VERDE : p.stock < 0 ? ROJO : GRIS },
    };
    if (p.deleted_at || !p.activo)
      fila.getCell(iEstado + 1).font = { size: 10, color: { argb: GRIS } };
  });

  // ── Totales ──
  const ultima = 5 + productos.length;
  const filaTotal = hoja.getRow(ultima + 1);
  filaTotal.getCell(3).value = 'TOTALES';
  columnas.forEach((c, i) => {
    const celda = filaTotal.getCell(i + 1);
    if (c.total === 'suma') {
      const letra = hoja.getColumn(i + 1).letter;
      celda.value = {
        formula: `SUBTOTAL(9,${letra}6:${letra}${ultima})`,
        result: r2(productos.reduce((s, p) => s + Number(c.valor(p) ?? 0), 0)),
      };
      if (c.formato) celda.numFmt = c.formato;
      celda.alignment = { horizontal: 'right' };
    }
    celda.font = { bold: true, size: 10, color: { argb: ROSA_OSCURO } };
    celda.fill = { type: 'pattern', pattern: 'solid', fgColor: { argb: 'FFF9E1EA' } };
    celda.border = { ...borde, top: { style: 'medium', color: { argb: ROSA_OSCURO } } };
  });
  filaTotal.height = 20;

  // Autofiltro de Excel en los títulos (SUBTOTAL respeta lo filtrado)
  hoja.autoFilter = { from: { row: 5, column: 1 }, to: { row: ultima, column: n } };

  // ── Descarga ──
  const buffer = await libro.xlsx.writeBuffer();
  const blob = new Blob([buffer], {
    type: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
  });
  const hoy = new Date();
  const p2 = (x: number) => String(x).padStart(2, '0');
  const nombre = `productos_${hoy.getFullYear()}-${p2(hoy.getMonth() + 1)}-${p2(hoy.getDate())}.xlsx`;
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = nombre;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 2000);
}
