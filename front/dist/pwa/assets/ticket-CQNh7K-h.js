import{n as e}from"./productos-mxvHCMPP.js";import{r as t}from"./formato-BXO746Rx.js";var n=`anchoTicketDuofarma`;function r(){return localStorage.getItem(n)===`58`?58:80}function i(e){localStorage.setItem(n,String(e))}function a(e){return String(e??``).replace(/&/g,`&amp;`).replace(/</g,`&lt;`).replace(/>/g,`&gt;`).replace(/"/g,`&quot;`)}var o=e=>(e??0).toLocaleString(`es-BO`,{minimumFractionDigits:2,maximumFractionDigits:2});function s(e){let t=e===80?72:48,n=e===80?11:9.5;return`
  @page { size: ${e}mm auto; margin: 0; }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  html, body { width: ${e}mm; }
  body { padding: 3mm ${(e-t)/2}mm 6mm; font-family: Arial, Helvetica, sans-serif;
         font-size: ${n}px; line-height: 1.25; color: #000; -webkit-print-color-adjust: exact; }
  .c { text-align: center; } .r { text-align: right; } .b { font-weight: 700; }
  .logo { width: 13mm; height: 13mm; border-radius: 50%; object-fit: cover; display: block; margin: 0 auto 1mm; }
  .empresa { font-size: ${n+4}px; font-weight: 800; letter-spacing: .5px; }
  .sub { font-size: ${n-1}px; }
  .titulo { margin: 1.5mm 0 1mm; padding: .8mm 0; border-top: 1px solid #000; border-bottom: 1px solid #000;
            font-weight: 800; font-size: ${n+1}px; letter-spacing: 1px; }
  .sep { border-top: 1px dashed #000; margin: 1.2mm 0; }
  table { width: 100%; border-collapse: collapse; }
  .kv td { padding: .2mm 0; vertical-align: top; }
  .kv td:first-child { white-space: nowrap; padding-right: 2mm; font-weight: 700; }
  .items th { font-size: ${n-1}px; text-align: right; border-bottom: 1px solid #000; padding-bottom: .5mm; }
  .items th:first-child { text-align: left; }
  .items td { padding-top: .6mm; }
  .items .nom { font-weight: 700; padding-top: 1mm; }
  .items .det td { font-size: ${n-1}px; text-align: right; }
  .items .det td:first-child { text-align: left; }
  .items .lote td { font-size: ${n-2}px; color: #333; padding-top: 0; }
  .total td { font-size: ${n+3}px; font-weight: 800; padding-top: 1mm; }
  .anulado { border: 2px solid #000; text-align: center; font-weight: 800; font-size: ${n+4}px;
             margin: 1.5mm 0; padding: .5mm; letter-spacing: 2px; }
  .firma { margin-top: 9mm; border-top: 1px solid #000; width: 70%; margin-left: 15%;
           text-align: center; font-size: ${n-1}px; padding-top: .5mm; }
  .pie { font-size: ${n-2}px; margin-top: 2mm; }`}function c(t,n,r){let i=n.reduce((e,t)=>e+t.cantidad,0),c=n.map(t=>`
      <tr><td colspan="3" class="nom">${a(t.producto)}</td></tr>
      <tr class="det"><td>${t.cantidad} ${a(t.unidad.toLowerCase())}</td>
        <td>x ${o(t.precio_compra)}</td><td class="b">${o(t.subtotal)}</td></tr>
      ${t.lote||t.fecha_vencimiento?`<tr class="lote"><td colspan="3">${t.lote?`Lote `+a(t.lote):``}${t.lote&&t.fecha_vencimiento?` · `:``}${t.fecha_vencimiento?`Vence `+e(t.fecha_vencimiento):``} · P.V. ${o(t.precio_venta)}</td></tr>`:`<tr class="lote"><td colspan="3">P. venta ${o(t.precio_venta)}</td></tr>`}`).join(``),l=new Date().toLocaleString(`es-BO`,{day:`2-digit`,month:`2-digit`,year:`numeric`,hour:`2-digit`,minute:`2-digit`});return`<!doctype html><html><head><meta charset="utf-8"><title>Compra ${t.id}</title>
  <style>${s(r)}</style></head><body>
  <div class="c">
    <img class="logo" src="${location.origin}/logo.jpg" onerror="this.remove()">
    <div class="empresa">DÚOFARMA</div>
    <div class="sub">Farmacia</div>
    <div class="titulo">${r===80?`NOTA DE COMPRA`:`COMPRA`} N° ${String(t.id).padStart(6,`0`)}</div>
  </div>
  ${t.estado===`ANULADO`?`<div class="anulado">ANULADA</div>`:``}
  <table class="kv">
    <tr><td>Fecha:</td><td>${e(t.fecha)}</td></tr>
    <tr><td>Proveedor:</td><td>${a(t.proveedor||`SIN PROVEEDOR`)}</td></tr>
    ${t.proveedor_nit?`<tr><td>NIT:</td><td>${a(t.proveedor_nit)}</td></tr>`:``}
    ${t.nro_factura?`<tr><td>Factura:</td><td>${a(t.nro_factura)}</td></tr>`:``}
    <tr><td>Registró:</td><td>${a(t.usuario)}</td></tr>
  </table>
  <div class="sep"></div>
  <table class="items">
    <thead><tr><th>Cant.</th><th>P. unit.</th><th>Subtotal</th></tr></thead>
    <tbody>${c}</tbody>
  </table>
  <div class="sep"></div>
  <table>
    <tr><td>Productos: ${n.length}</td><td class="r">Unidades: ${i}</td></tr>
    <tr class="total"><td>TOTAL Bs</td><td class="r">${o(t.total)}</td></tr>
  </table>
  ${t.observacion?`<div class="sep"></div><div><b>Obs.:</b> ${a(t.observacion)}</div>`:``}
  <div class="firma">Recibí conforme</div>
  <div class="c pie">Impreso ${l}</div>
  </body></html>`}function l(e){let t=document.createElement(`iframe`);t.style.cssText=`position:fixed;right:0;bottom:0;width:0;height:0;border:0;visibility:hidden`,document.body.appendChild(t);let n=t.contentDocument;n.open(),n.write(e),n.close();let r=()=>{t.contentWindow?.focus(),t.contentWindow?.print(),setTimeout(()=>t.remove(),1e3)},i=n.querySelector(`img`);if(i&&!i.complete){let e=setTimeout(r,1500);i.onload=i.onerror=()=>{clearTimeout(e),r()}}else setTimeout(r,100)}function u(e,t,n=r()){l(c(e,t,n))}function d(n,r,i){let c=new Map;for(let e of r){let t=`${e.producto_id}-${e.precio_venta}`,n=c.get(t);n?(n.cantidad+=e.cantidad,n.subtotal+=e.subtotal):c.set(t,{producto:e.producto,cantidad:e.cantidad,precio:e.precio_venta,subtotal:e.subtotal})}let l=[...c.values()],u=l.reduce((e,t)=>e+t.cantidad,0),d=l.map(e=>`
      <tr><td colspan="3" class="nom">${a(e.producto)}</td></tr>
      <tr class="det"><td>${e.cantidad}</td><td>x ${o(e.precio)}</td><td class="b">${o(e.subtotal)}</td></tr>`).join(``),f=n.tipo_pago===`MIXTO`?`<tr><td>Efectivo</td><td class="r">${o(n.monto_efectivo)}</td></tr>
         <tr><td>QR</td><td class="r">${o(n.monto_qr)}</td></tr>`:`<tr><td>Pago</td><td class="r">${a(n.tipo_pago)}</td></tr>`;return`<!doctype html><html><head><meta charset="utf-8"><title>Recibo ${n.id}</title>
  <style>${s(i)}</style></head><body>
  <div class="c">
    <img class="logo" src="${location.origin}/logo.jpg" onerror="this.remove()">
    <div class="empresa">DÚOFARMA</div>
    <div class="sub">Farmacia${n.sucursal?` · ${a(n.sucursal)}`:``}</div>
    <div class="titulo">RECIBO N° ${String(n.id).padStart(6,`0`)}</div>
  </div>
  ${n.estado===`ANULADO`?`<div class="anulado">ANULADO</div>`:``}
  <table class="kv">
    <tr><td>Fecha:</td><td>${t(n.created_at)||e(n.fecha)}</td></tr>
    <tr><td>Cliente:</td><td>${a(n.cliente||`S/N`)}</td></tr>
    ${n.cliente_ci_nit&&n.cliente_ci_nit!==`0`?`<tr><td>CI/NIT:</td><td>${a(n.cliente_ci_nit)}</td></tr>`:``}
    <tr><td>Atendió:</td><td>${a(n.usuario)}</td></tr>
  </table>
  <div class="sep"></div>
  <table class="items">
    <thead><tr><th>Cant.</th><th>P. unit.</th><th>Subtotal</th></tr></thead>
    <tbody>${d}</tbody>
  </table>
  <div class="sep"></div>
  <table>
    <tr><td>Productos: ${l.length}</td><td class="r">Unidades: ${u}</td></tr>
    <tr class="total"><td>TOTAL Bs</td><td class="r">${o(n.total)}</td></tr>
    ${f}
  </table>
  <div class="sep"></div>
  <div class="c b">¡Gracias por su compra!</div>
  <div class="c pie">No válido como factura · Impreso ${new Date().toLocaleString(`es-BO`,{day:`2-digit`,month:`2-digit`,year:`numeric`,hour:`2-digit`,minute:`2-digit`})}</div>
  </body></html>`}function f(e,t,n=r()){l(d(e,t,n))}export{f as i,i as n,u as r,r as t};