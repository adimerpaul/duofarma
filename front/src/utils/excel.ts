// Exporta ventas, ingresos y egresos a un Excel con formato profesional.
// ExcelJS se carga solo cuando se usa (no pesa en el resto del sistema).
import type { Venta } from '@/types/venta';

const ROSA = 'FFC2527F';
const ROSA_OSCURO = 'FF7D3150';
const ROSA_CLARO = 'FFFDF3F7';
const BORDE = 'FFE7C8D6';
const MONEDA = '#,##0.00 "Bs"';

const TIPO_TEXTO = { VENTA: 'Venta', INGRESO: 'Ingreso', EGRESO: 'Egreso' } as const;
const TIPO_COLOR = { VENTA: 'FF2E7D32', INGRESO: 'FF1565C0', EGRESO: 'FFC62845' } as const;

interface Opciones {
  desde: string; // yyyy-mm-dd
  hasta: string;
  usuario: string;
  sucursal?: string; // sucursal filtrada (sin valor = todas)
}

// La API guarda en UTC: se pasa a la hora local para que Excel muestre la hora correcta
function fechaLocal(valor: string): Date {
  const d = new Date(/[zZ]|[+-]\d\d:\d\d$/.test(valor) ? valor : valor + 'Z');
  return new Date(d.getTime() - d.getTimezoneOffset() * 60000);
}

const dmy = (iso: string) => iso.split('-').reverse().join('/');
const r2 = (n: number) => Math.round(n * 100) / 100;

export async function exportarVentas(filas: Venta[], op: Opciones) {
  const { default: ExcelJS } = await import('exceljs');
  const libro = new ExcelJS.Workbook();
  libro.creator = 'Farmacia DúoFarma';
  libro.created = new Date();

  const borde = {
    top: { style: 'thin', color: { argb: BORDE } },
    left: { style: 'thin', color: { argb: BORDE } },
    bottom: { style: 'thin', color: { argb: BORDE } },
    right: { style: 'thin', color: { argb: BORDE } },
  } as const;

  // ── Hoja 1: movimientos ───────────────────────────────
  const hoja = libro.addWorksheet('Movimientos', {
    views: [{ state: 'frozen', ySplit: 5 }],
    pageSetup: { orientation: 'landscape', fitToPage: true, fitToWidth: 1, fitToHeight: 0 },
  });

  const columnas = [
    { titulo: 'N°', ancho: 8 },
    { titulo: 'Fecha y hora', ancho: 17 },
    { titulo: 'Tipo', ancho: 10 },
    { titulo: 'Cliente / Persona', ancho: 28 },
    { titulo: 'Concepto', ancho: 30 },
    { titulo: 'Productos', ancho: 10 },
    { titulo: 'Pago', ancho: 10 },
    { titulo: 'Efectivo', ancho: 13 },
    { titulo: 'QR', ancho: 13 },
    { titulo: 'Total', ancho: 14 },
    { titulo: 'Usuario', ancho: 20 },
    { titulo: 'Sucursal', ancho: 18 },
    { titulo: 'Estado', ancho: 10 },
  ];
  hoja.columns = columnas.map((c) => ({ width: c.ancho }));
  const ultimaCol = columnas.length;

  // Encabezado del reporte
  hoja.mergeCells(1, 1, 1, ultimaCol);
  const titulo = hoja.getCell(1, 1);
  titulo.value = 'FARMACIA DÚOFARMA';
  titulo.font = { bold: true, size: 16, color: { argb: 'FFFFFFFF' } };
  titulo.fill = { type: 'pattern', pattern: 'solid', fgColor: { argb: ROSA } };
  titulo.alignment = { vertical: 'middle', horizontal: 'center' };
  hoja.getRow(1).height = 28;

  hoja.mergeCells(2, 1, 2, ultimaCol);
  const sub = hoja.getCell(2, 1);
  sub.value = 'Reporte de ventas, ingresos y egresos';
  sub.font = { bold: true, size: 12, color: { argb: ROSA_OSCURO } };
  sub.alignment = { horizontal: 'center' };

  hoja.mergeCells(3, 1, 3, ultimaCol);
  const rango = hoja.getCell(3, 1);
  rango.value = `Sucursal: ${op.sucursal ?? 'Todas'}  ·  Del ${dmy(op.desde)} al ${dmy(op.hasta)}  ·  Generado el ${new Date().toLocaleString('es-BO')} por ${op.usuario}`;
  rango.font = { italic: true, size: 9, color: { argb: 'FF7A6470' } };
  rango.alignment = { horizontal: 'center' };

  // Títulos de columna
  const filaTitulos = hoja.getRow(5);
  columnas.forEach((c, i) => {
    const celda = filaTitulos.getCell(i + 1);
    celda.value = c.titulo;
    celda.font = { bold: true, color: { argb: 'FFFFFFFF' } };
    celda.fill = { type: 'pattern', pattern: 'solid', fgColor: { argb: ROSA_OSCURO } };
    celda.alignment = { vertical: 'middle', horizontal: 'center', wrapText: true };
    celda.border = borde;
  });
  filaTitulos.height = 22;

  // Datos (del más antiguo al más reciente)
  const ordenadas = [...filas].sort((a, b) => a.id - b.id);
  ordenadas.forEach((v, i) => {
    const anulada = v.estado !== 'ACTIVO';
    const fila = hoja.addRow([
      v.id,
      fechaLocal(v.created_at),
      TIPO_TEXTO[v.tipo],
      v.cliente,
      v.concepto ?? (v.tipo === 'VENTA' ? 'Venta de productos' : ''),
      v.tipo === 'VENTA' ? v.items : null,
      v.tipo_pago,
      v.tipo === 'EGRESO' ? -v.monto_efectivo : v.monto_efectivo,
      v.tipo === 'EGRESO' ? -v.monto_qr : v.monto_qr,
      v.tipo === 'EGRESO' ? -v.total : v.total, // el egreso resta
      v.usuario ?? '',
      v.sucursal ?? '',
      anulada ? 'Anulado' : 'Activo',
    ]);
    fila.eachCell({ includeEmpty: true }, (celda, col) => {
      celda.border = borde;
      celda.alignment = {
        vertical: 'middle',
        horizontal: col <= 2 || col >= 6 ? 'center' : 'left',
      };
      if (i % 2 === 1)
        celda.fill = { type: 'pattern', pattern: 'solid', fgColor: { argb: ROSA_CLARO } };
      if (anulada) celda.font = { italic: true, strike: true, color: { argb: 'FF9E9E9E' } };
    });
    fila.getCell(2).numFmt = 'dd/mm/yyyy hh:mm';
    for (const col of [8, 9, 10]) {
      fila.getCell(col).numFmt = MONEDA;
      fila.getCell(col).alignment = { horizontal: 'right' };
    }
    if (!anulada) {
      fila.getCell(3).font = { bold: true, color: { argb: TIPO_COLOR[v.tipo] } };
      fila.getCell(10).font = { bold: true, color: { argb: TIPO_COLOR[v.tipo] } };
    }
  });

  // Filtros en los títulos (como en Excel)
  hoja.autoFilter = {
    from: { row: 5, column: 1 },
    to: { row: 5 + ordenadas.length, column: ultimaCol },
  };

  // ── Totales (solo lo activo) ──────────────────────────
  const activas = filas.filter((v) => v.estado === 'ACTIVO');
  const suma = (tipo: Venta['tipo'], campo: 'total' | 'monto_efectivo' | 'monto_qr') =>
    r2(activas.filter((v) => v.tipo === tipo).reduce((s, v) => s + v[campo], 0));
  const cuenta = (tipo: Venta['tipo']) => activas.filter((v) => v.tipo === tipo).length;

  const neto = (campo: 'total' | 'monto_efectivo' | 'monto_qr') =>
    r2(suma('VENTA', campo) + suma('INGRESO', campo) - suma('EGRESO', campo));

  const totales: [string, number, string][] = [
    ['Total ventas', suma('VENTA', 'total'), TIPO_COLOR.VENTA],
    ['Total ingresos', suma('INGRESO', 'total'), TIPO_COLOR.INGRESO],
    ['Total egresos', -suma('EGRESO', 'total'), TIPO_COLOR.EGRESO],
    ['SALDO EN CAJA', neto('total'), ROSA_OSCURO],
  ];
  hoja.addRow([]);
  for (const [texto, valor, color] of totales) {
    const fila = hoja.addRow([]);
    hoja.mergeCells(fila.number, 7, fila.number, 9);
    const etiqueta = fila.getCell(7);
    etiqueta.value = texto;
    etiqueta.font = { bold: true, color: { argb: color } };
    etiqueta.alignment = { horizontal: 'right' };
    const celda = fila.getCell(10);
    celda.value = valor;
    celda.numFmt = MONEDA;
    celda.font = { bold: true, color: { argb: color }, size: texto === 'SALDO EN CAJA' ? 12 : 11 };
    celda.border = borde;
    if (texto === 'SALDO EN CAJA') {
      celda.fill = { type: 'pattern', pattern: 'solid', fgColor: { argb: ROSA_CLARO } };
    }
  }

  // ── Hoja 2: resumen ───────────────────────────────────
  const res = libro.addWorksheet('Resumen');
  res.columns = [{ width: 26 }, { width: 12 }, { width: 16 }, { width: 16 }, { width: 16 }];
  res.mergeCells('A1:E1');
  const t2 = res.getCell('A1');
  t2.value = `Resumen del ${dmy(op.desde)} al ${dmy(op.hasta)}`;
  t2.font = { bold: true, size: 14, color: { argb: 'FFFFFFFF' } };
  t2.fill = { type: 'pattern', pattern: 'solid', fgColor: { argb: ROSA } };
  t2.alignment = { horizontal: 'center', vertical: 'middle' };
  res.getRow(1).height = 26;

  const titulosRes = ['Concepto', 'Cantidad', 'Efectivo', 'QR', 'Total'];
  const filaT = res.getRow(3);
  titulosRes.forEach((t, i) => {
    const c = filaT.getCell(i + 1);
    c.value = t;
    c.font = { bold: true, color: { argb: 'FFFFFFFF' } };
    c.fill = { type: 'pattern', pattern: 'solid', fgColor: { argb: ROSA_OSCURO } };
    c.alignment = { horizontal: 'center' };
    c.border = borde;
  });

  const filasRes: [string, number | string, number, number, number, string][] = [
    [
      'Ventas de productos',
      cuenta('VENTA'),
      suma('VENTA', 'monto_efectivo'),
      suma('VENTA', 'monto_qr'),
      suma('VENTA', 'total'),
      TIPO_COLOR.VENTA,
    ],
    [
      'Ingresos',
      cuenta('INGRESO'),
      suma('INGRESO', 'monto_efectivo'),
      suma('INGRESO', 'monto_qr'),
      suma('INGRESO', 'total'),
      TIPO_COLOR.INGRESO,
    ],
    [
      'Egresos (restan)',
      cuenta('EGRESO'),
      -suma('EGRESO', 'monto_efectivo'),
      -suma('EGRESO', 'monto_qr'),
      -suma('EGRESO', 'total'),
      TIPO_COLOR.EGRESO,
    ],
    ['SALDO', '', neto('monto_efectivo'), neto('monto_qr'), neto('total'), ROSA_OSCURO],
  ];
  for (const [concepto, cantidad, efectivo, qr, total, color] of filasRes) {
    const fila = res.addRow([concepto, cantidad, efectivo, qr, total]);
    fila.eachCell({ includeEmpty: true }, (c, col) => {
      c.border = borde;
      c.font = { bold: concepto === 'SALDO', color: { argb: color } };
      if (col >= 3) c.numFmt = MONEDA;
      if (col === 2) c.alignment = { horizontal: 'center' };
    });
    if (concepto === 'SALDO') {
      fila.eachCell(
        (c) => (c.fill = { type: 'pattern', pattern: 'solid', fgColor: { argb: ROSA_CLARO } }),
      );
    }
  }
  const anuladas = filas.length - activas.length;
  if (anuladas > 0) {
    res.addRow([]);
    const nota = res.addRow([
      `Hay ${anuladas} registro(s) anulado(s): no se suman en los totales.`,
    ]);
    nota.getCell(1).font = { italic: true, size: 9, color: { argb: 'FF9E9E9E' } };
  }

  // ── Descargar ─────────────────────────────────────────
  const buffer = await libro.xlsx.writeBuffer();
  const blob = new Blob([buffer], {
    type: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
  });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = `DuoFarma_ventas_${op.desde}_al_${op.hasta}.xlsx`;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
