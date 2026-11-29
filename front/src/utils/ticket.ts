// Impresión de comprobantes en impresoras térmicas (80 mm o 58 mm).
// Arma un HTML mínimo, lo carga en un iframe oculto y abre el diálogo de impresión.
import type { Compra, DetalleCompra } from '@/types/producto';
import type { DetalleVenta, Venta } from '@/types/venta';
import { fecha } from '@/utils/productos';
import { fechaHora } from '@/utils/formato';

export type AnchoPapel = 80 | 58;

const ANCHO_KEY = 'anchoTicketDuofarma';

export function anchoGuardado(): AnchoPapel {
  return localStorage.getItem(ANCHO_KEY) === '58' ? 58 : 80;
}
export function guardarAncho(ancho: AnchoPapel) {
  localStorage.setItem(ANCHO_KEY, String(ancho));
}

function esc(texto: string | number | null | undefined): string {
  return String(texto ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

const n2 = (v: number) =>
  (v ?? 0).toLocaleString('es-BO', { minimumFractionDigits: 2, maximumFractionDigits: 2 });

function estilos(ancho: AnchoPapel): string {
  // Área imprimible real: ~72 mm en papel de 80, ~48 mm en papel de 58
  const util = ancho === 80 ? 72 : 48;
  const base = ancho === 80 ? 11 : 9.5;
  return `
  @page { size: ${ancho}mm auto; margin: 0; }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  html, body { width: ${ancho}mm; }
  body { padding: 3mm ${(ancho - util) / 2}mm 6mm; font-family: Arial, Helvetica, sans-serif;
         font-size: ${base}px; line-height: 1.25; color: #000; -webkit-print-color-adjust: exact; }
  .c { text-align: center; } .r { text-align: right; } .b { font-weight: 700; }
  .logo { width: 13mm; height: 13mm; border-radius: 50%; object-fit: cover; display: block; margin: 0 auto 1mm; }
  .empresa { font-size: ${base + 4}px; font-weight: 800; letter-spacing: .5px; }
  .sub { font-size: ${base - 1}px; }
  .titulo { margin: 1.5mm 0 1mm; padding: .8mm 0; border-top: 1px solid #000; border-bottom: 1px solid #000;
            font-weight: 800; font-size: ${base + 1}px; letter-spacing: 1px; }
  .sep { border-top: 1px dashed #000; margin: 1.2mm 0; }
  table { width: 100%; border-collapse: collapse; }
  .kv td { padding: .2mm 0; vertical-align: top; }
  .kv td:first-child { white-space: nowrap; padding-right: 2mm; font-weight: 700; }
  .items th { font-size: ${base - 1}px; text-align: right; border-bottom: 1px solid #000; padding-bottom: .5mm; }
  .items th:first-child { text-align: left; }
  .items td { padding-top: .6mm; }
  .items .nom { font-weight: 700; padding-top: 1mm; }
  .items .det td { font-size: ${base - 1}px; text-align: right; }
  .items .det td:first-child { text-align: left; }
  .items .lote td { font-size: ${base - 2}px; color: #333; padding-top: 0; }
  .total td { font-size: ${base + 3}px; font-weight: 800; padding-top: 1mm; }
  .anulado { border: 2px solid #000; text-align: center; font-weight: 800; font-size: ${base + 4}px;
             margin: 1.5mm 0; padding: .5mm; letter-spacing: 2px; }
  .firma { margin-top: 9mm; border-top: 1px solid #000; width: 70%; margin-left: 15%;
           text-align: center; font-size: ${base - 1}px; padding-top: .5mm; }
  .pie { font-size: ${base - 2}px; margin-top: 2mm; }`;
}

export function htmlCompra(compra: Compra, detalles: DetalleCompra[], ancho: AnchoPapel): string {
  const unidades = detalles.reduce((s, d) => s + d.cantidad, 0);
  const filas = detalles
    .map(
      (d) => `
      <tr><td colspan="3" class="nom">${esc(d.producto)}</td></tr>
      <tr class="det"><td>${d.cantidad} ${esc(d.unidad.toLowerCase())}</td>
        <td>x ${n2(d.precio_compra)}</td><td class="b">${n2(d.subtotal)}</td></tr>
      ${
        d.lote || d.fecha_vencimiento
          ? `<tr class="lote"><td colspan="3">${d.lote ? 'Lote ' + esc(d.lote) : ''}${
              d.lote && d.fecha_vencimiento ? ' · ' : ''
            }${d.fecha_vencimiento ? 'Vence ' + fecha(d.fecha_vencimiento) : ''} · P.V. ${n2(d.precio_venta)}</td></tr>`
          : `<tr class="lote"><td colspan="3">P. venta ${n2(d.precio_venta)}</td></tr>`
      }`,
    )
    .join('');

  const impreso = new Date().toLocaleString('es-BO', {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });

  return `<!doctype html><html><head><meta charset="utf-8"><title>Compra ${compra.id}</title>
  <style>${estilos(ancho)}</style></head><body>
  <div class="c">
    <img class="logo" src="${location.origin}/logo.jpg" onerror="this.remove()">
    <div class="empresa">DÚOFARMA</div>
    <div class="sub">Farmacia</div>
    <div class="titulo">${ancho === 80 ? 'NOTA DE COMPRA' : 'COMPRA'} N° ${String(compra.id).padStart(6, '0')}</div>
  </div>
  ${compra.estado === 'ANULADO' ? '<div class="anulado">ANULADA</div>' : ''}
  <table class="kv">
    <tr><td>Fecha:</td><td>${fecha(compra.fecha)}</td></tr>
    <tr><td>Proveedor:</td><td>${esc(compra.proveedor || 'SIN PROVEEDOR')}</td></tr>
    ${compra.proveedor_nit ? `<tr><td>NIT:</td><td>${esc(compra.proveedor_nit)}</td></tr>` : ''}
    ${compra.nro_factura ? `<tr><td>Factura:</td><td>${esc(compra.nro_factura)}</td></tr>` : ''}
    <tr><td>Registró:</td><td>${esc(compra.usuario)}</td></tr>
  </table>
  <div class="sep"></div>
  <table class="items">
    <thead><tr><th>Cant.</th><th>P. unit.</th><th>Subtotal</th></tr></thead>
    <tbody>${filas}</tbody>
  </table>
  <div class="sep"></div>
  <table>
    <tr><td>Productos: ${detalles.length}</td><td class="r">Unidades: ${unidades}</td></tr>
    <tr class="total"><td>TOTAL Bs</td><td class="r">${n2(compra.total)}</td></tr>
  </table>
  ${compra.observacion ? `<div class="sep"></div><div><b>Obs.:</b> ${esc(compra.observacion)}</div>` : ''}
  <div class="firma">Recibí conforme</div>
  <div class="c pie">Impreso ${impreso}</div>
  </body></html>`;
}

// Imprime sin abrir otra pestaña
export function imprimirHtml(html: string) {
  const iframe = document.createElement('iframe');
  iframe.style.cssText =
    'position:fixed;right:0;bottom:0;width:0;height:0;border:0;visibility:hidden';
  document.body.appendChild(iframe);
  const doc = iframe.contentDocument!;
  doc.open();
  doc.write(html);
  doc.close();

  const imprimir = () => {
    iframe.contentWindow?.focus();
    iframe.contentWindow?.print();
    setTimeout(() => iframe.remove(), 1000);
  };
  // Espera a que cargue el logo (si no carga en 1.5 s, imprime igual)
  const img = doc.querySelector('img');
  if (img && !img.complete) {
    const t = setTimeout(imprimir, 1500);
    img.onload = img.onerror = () => {
      clearTimeout(t);
      imprimir();
    };
  } else {
    setTimeout(imprimir, 100);
  }
}

export function imprimirCompra(compra: Compra, detalles: DetalleCompra[], ancho = anchoGuardado()) {
  imprimirHtml(htmlCompra(compra, detalles, ancho));
}

// ── Recibo de venta ──────────────────────────────────────
// Un producto puede salir de varios lotes: en el recibo se junta en una línea.
export function htmlVenta(venta: Venta, detalles: DetalleVenta[], ancho: AnchoPapel): string {
  const lineas = new Map<
    string,
    { producto: string; cantidad: number; precio: number; subtotal: number }
  >();
  for (const d of detalles) {
    const clave = `${d.producto_id}-${d.precio_venta}`;
    const l = lineas.get(clave);
    if (l) {
      l.cantidad += d.cantidad;
      l.subtotal += d.subtotal;
    } else {
      lineas.set(clave, {
        producto: d.producto,
        cantidad: d.cantidad,
        precio: d.precio_venta,
        subtotal: d.subtotal,
      });
    }
  }
  const items = [...lineas.values()];
  const unidades = items.reduce((s, l) => s + l.cantidad, 0);
  const filas = items
    .map(
      (l) => `
      <tr><td colspan="3" class="nom">${esc(l.producto)}</td></tr>
      <tr class="det"><td>${l.cantidad}</td><td>x ${n2(l.precio)}</td><td class="b">${n2(l.subtotal)}</td></tr>`,
    )
    .join('');

  const pago =
    venta.tipo_pago === 'MIXTO'
      ? `<tr><td>Efectivo</td><td class="r">${n2(venta.monto_efectivo)}</td></tr>
         <tr><td>QR</td><td class="r">${n2(venta.monto_qr)}</td></tr>`
      : `<tr><td>Pago</td><td class="r">${esc(venta.tipo_pago)}</td></tr>`;

  return `<!doctype html><html><head><meta charset="utf-8"><title>Recibo ${venta.id}</title>
  <style>${estilos(ancho)}</style></head><body>
  <div class="c">
    <img class="logo" src="${location.origin}/logo.jpg" onerror="this.remove()">
    <div class="empresa">DÚOFARMA</div>
    <div class="sub">Farmacia${venta.sucursal ? ` · ${esc(venta.sucursal)}` : ''}</div>
    <div class="titulo">RECIBO N° ${String(venta.id).padStart(6, '0')}</div>
  </div>
  ${venta.estado === 'ANULADO' ? '<div class="anulado">ANULADO</div>' : ''}
  <table class="kv">
    <tr><td>Fecha:</td><td>${fechaHora(venta.created_at) || fecha(venta.fecha)}</td></tr>
    <tr><td>Cliente:</td><td>${esc(venta.cliente || 'S/N')}</td></tr>
    ${venta.cliente_ci_nit && venta.cliente_ci_nit !== '0' ? `<tr><td>CI/NIT:</td><td>${esc(venta.cliente_ci_nit)}</td></tr>` : ''}
    <tr><td>Atendió:</td><td>${esc(venta.usuario)}</td></tr>
  </table>
  <div class="sep"></div>
  <table class="items">
    <thead><tr><th>Cant.</th><th>P. unit.</th><th>Subtotal</th></tr></thead>
    <tbody>${filas}</tbody>
  </table>
  <div class="sep"></div>
  <table>
    <tr><td>Productos: ${items.length}</td><td class="r">Unidades: ${unidades}</td></tr>
    <tr class="total"><td>TOTAL Bs</td><td class="r">${n2(venta.total)}</td></tr>
    ${pago}
  </table>
  <div class="sep"></div>
  <div class="c b">¡Gracias por su compra!</div>
  <div class="c pie">No válido como factura · Impreso ${new Date().toLocaleString('es-BO', {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  })}</div>
  </body></html>`;
}

export function imprimirVenta(venta: Venta, detalles: DetalleVenta[], ancho = anchoGuardado()) {
  imprimirHtml(htmlVenta(venta, detalles, ancho));
}
