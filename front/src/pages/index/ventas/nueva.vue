<template>
  <q-page class="q-pa-xs">
    <!-- Sucursal donde se vende: bien visible y con su color -->
    <div
      class="barra-sucursal row items-center no-wrap q-mb-xs"
      :style="{ background: sucursal.color.value }"
    >
      <q-icon name="store" size="22px" class="q-mr-sm" />
      <span class="barra-sucursal__etiqueta">Vendiendo en</span>
      <span class="barra-sucursal__nombre ellipsis">{{ sucursal.nombre.value }}</span>
      <q-space />
      <span class="barra-sucursal__nota gt-sm">El stock y la venta son de esta sucursal</span>
    </div>
    <q-banner v-if="rehaciendo" dense rounded class="bg-orange-1 text-orange-10 q-mb-xs">
      <template #avatar><q-icon name="edit_note" color="warning" /></template>
      Corrigiendo la venta <b>#{{ rehaciendo }}</b> (ya anulada): se cargaron sus productos, precios
      y cliente. Ajusta lo que necesites y cobra para registrar la venta nueva.
    </q-banner>
    <div class="row q-col-gutter-xs">
      <!-- PRODUCTOS -->
      <div class="col-12 col-md-8">
        <div class="row items-center q-col-gutter-xs q-mb-xs">
          <div class="col-12 col-sm">
            <q-input
              v-model="buscar"
              :placeholder="
                conGenerico
                  ? 'Buscar producto (nombre, genérico, marca o código)'
                  : 'Buscar producto (nombre, marca o código)'
              "
              dense
              outlined
              clearable
              debounce="400"
              bg-color="white"
              autofocus
            >
              <template #prepend><q-icon name="search" /></template>
            </q-input>
          </div>
          <div class="col-auto">
            <q-toggle v-model="soloConStock" label="Solo con stock" dense size="sm" />
            <q-toggle v-model="conGenerico" label="Genérico" dense size="sm" class="q-ml-sm">
              <q-tooltip>Buscar también por nombre genérico (principio activo)</q-tooltip>
            </q-toggle>
          </div>
          <div class="col-auto">
            <q-btn
              flat
              round
              dense
              color="grey-7"
              icon="refresh"
              :loading="cargando"
              @click="cargar"
            >
              <q-tooltip>Actualizar productos</q-tooltip>
            </q-btn>
          </div>
          <div v-if="puedeCrearProducto" class="col-auto">
            <q-btn
              unelevated
              dense
              no-caps
              color="secondary"
              icon="add_box"
              label="Producto rápido"
              class="q-px-sm"
              @click="productoRapido = true"
            >
              <q-tooltip>Crear un producto nuevo y agregarlo a la venta</q-tooltip>
            </q-btn>
          </div>
        </div>

        <ProductoRapidoDialog
          v-model="productoRapido"
          :nombre-inicial="buscar ?? ''"
          @listo="alCrearProducto"
        />

        <div v-if="paginas > 1" class="flex flex-center q-mb-xs">
          <q-pagination
            v-model="pagina"
            :max="paginas"
            :max-pages="6"
            boundary-numbers
            dense
            @update:model-value="cargar"
          />
        </div>

        <div v-if="productos.length" class="grilla">
          <div v-for="p in productos" :key="p.id">
            <q-card
              flat
              bordered
              class="producto"
              :class="{
                'producto--en-canasta': enCanasta(p.id),
                'producto--sin-stock': p.stock <= 0,
                'producto--soltar': soltandoSobre === p.id,
              }"
              @click="void agregar(p)"
              @dragover="(e: DragEvent) => alArrastrar(e, p)"
              @dragleave="(e: DragEvent) => alSalir(e, p)"
              @drop.prevent.stop="(e: DragEvent) => alSoltar(e, p)"
            >
              <div class="producto__img">
                <div v-if="subiendoFoto.has(p.id)" class="producto__subiendo">
                  <q-spinner size="28px" color="primary" />
                </div>
                <img
                  v-if="imagenProductoUrl(p.imagen) && !fallidas.has(p.id)"
                  :src="imagenProductoUrl(p.imagen)!"
                  alt=""
                  loading="lazy"
                  @error="fallidas.add(p.id)"
                />
                <q-icon v-else name="medication" color="pink-3" size="44px" />
                <q-badge v-if="p.stock <= 0" color="black" class="badge-sin-stock">
                  SIN STOCK
                </q-badge>
                <q-badge v-if="enCanasta(p.id)" color="positive" class="badge-cantidad shadow-2">
                  {{ cantidadEnCanasta(p.id) }}
                </q-badge>
                <div class="producto__nombre">{{ p.nombre }}</div>
              </div>
              <div class="producto__precio">
                <small>Bs</small> <strong>{{ monto(p.precio_venta) }}</strong>
              </div>
              <div class="producto__stock" :class="claseStock(p.stock)">
                {{ p.stock > 0 ? p.stock + ' disp.' : 'Sin stock' }} · {{ p.unidad }}
              </div>
            </q-card>
          </div>
        </div>
        <q-card v-else-if="!cargando" flat bordered class="q-pa-lg text-center text-grey-6">
          <q-icon name="inventory_2" size="80px" />
          <div class="text-weight-bold">No encontramos productos para tu búsqueda.</div>
        </q-card>
      </div>

      <!-- CANASTA -->
      <div class="col-12 col-md-4">
        <q-card
          ref="canastaRef"
          flat
          bordered
          class="canasta"
          :style="altoCanasta ? { height: altoCanasta + 'px' } : undefined"
        >
          <div class="row items-center no-wrap q-px-sm" style="min-height: 34px">
            <q-icon name="shopping_basket" color="primary" size="18px" class="q-mr-xs" />
            <span class="text-weight-bold">Canasta ({{ canasta.length }})</span>
            <q-badge
              class="q-ml-xs"
              :style="{ background: sucursal.color.value }"
              :label="sucursal.nombre.value"
            >
              <q-tooltip>La venta se registra y descuenta stock de esta sucursal</q-tooltip>
            </q-badge>
            <q-space />
            <q-btn
              v-if="canasta.length"
              flat
              dense
              no-caps
              size="sm"
              color="negative"
              icon="delete_sweep"
              label="Vaciar"
              @click="vaciar"
            />
          </div>
          <q-separator />

          <div class="canasta__lista">
            <div
              v-if="!canasta.length"
              class="column flex-center full-height q-pa-md text-grey-6 text-center"
            >
              <q-icon name="o_shopping_basket" size="48px" />
              <div class="text-caption">Haz clic sobre un producto para agregarlo.</div>
            </div>
            <div
              v-for="(it, i) in canasta"
              :key="it.uid"
              class="renglon"
              :class="{ 'renglon--sin-stock': it.cantidad > it.stock }"
            >
              <ProductoFoto :imagen="it.imagen" size="30px" />
              <div class="renglon__info">
                <div class="renglon__nombre" :title="it.nombre">{{ it.nombre }}</div>
                <div class="renglon__datos row items-center no-wrap">
                  <span class="q-mr-xs">Bs</span>
                  <q-input
                    v-model.number="it.precio_venta"
                    type="number"
                    min="0"
                    step="0.1"
                    dense
                    outlined
                    hide-bottom-space
                    input-class="text-right"
                    class="precio"
                    :class="{ 'precio--cambiado': it.precio_venta !== it.precio_lista }"
                    :error="!precioValido(it)"
                    @focus="($event.target as HTMLInputElement).select()"
                    @update:model-value="precioCambiado(it)"
                  >
                    <q-tooltip v-if="it.precio_venta !== it.precio_lista">
                      Precio de lista: {{ bs(it.precio_lista) }}
                    </q-tooltip>
                  </q-input>
                  <span class="q-mx-xs">·</span>
                  <span v-if="it.cantidad > it.stock" class="text-negative text-weight-bold">
                    sin stock ({{ it.stock }})
                  </span>
                  <span v-else>stock {{ it.stock }}</span>
                </div>
                <!-- Precio distinto al de lista: puede quedar para la próxima venta -->
                <q-checkbox
                  v-if="
                    puedeCambiarPrecio && it.precio_venta !== it.precio_lista && precioValido(it)
                  "
                  v-model="it.nuevo_precio"
                  dense
                  size="xs"
                  class="nuevo-precio"
                  :label="`Guardar ${bs(it.precio_venta)} como nuevo precio (antes ${bs(it.precio_lista)})`"
                />
                <!-- Lote del que sale este renglón (se eligió al agregar) -->
                <div v-if="loteElegido(it)" class="lote-unico">
                  <q-icon name="inventory_2" size="11px" /> Lote
                  {{ textoLote(loteElegido(it)!) }}
                </div>
                <div
                  v-if="loteElegido(it) && it.cantidad > libre(loteElegido(it)!)"
                  class="lote-unico text-orange-9"
                >
                  Este lote tiene {{ libre(loteElegido(it)!) }}: el resto sale de otros lotes
                </div>
              </div>
              <div class="renglon__cantidad">
                <q-btn flat round dense size="xs" icon="remove" @click="cambiar(it, -1)" />
                <q-input
                  v-model.number="it.cantidad"
                  type="number"
                  min="1"
                  dense
                  outlined
                  hide-bottom-space
                  input-class="text-center"
                  class="cantidad"
                  :error="!cantidadValida(it)"
                />
                <q-btn flat round dense size="xs" icon="add" @click="cambiar(it, 1)" />
              </div>
              <div class="renglon__subtotal">
                <!-- Se puede escribir el total del renglón: calcula el precio unitario -->
                <input
                  :value="subtotal(it).toFixed(2)"
                  type="number"
                  min="0"
                  step="0.01"
                  class="subtotal-input"
                  title="Escribe el total y se calcula el precio (total ÷ cantidad)"
                  @focus="($event.target as HTMLInputElement).select()"
                  @change="fijarSubtotal(it, $event)"
                  @keydown.enter.prevent="($event.target as HTMLInputElement).blur()"
                />
                <div v-if="verGanancias" class="ganancia" :class="colorGanancia(gananciaDe(it))">
                  {{ gananciaDe(it) >= 0 ? '+' : '' }}{{ monto(gananciaDe(it)) }}
                </div>
              </div>
              <q-btn
                flat
                round
                dense
                size="xs"
                icon="close"
                color="negative"
                @click="canasta.splice(i, 1)"
              />
            </div>
          </div>

          <q-separator />
          <div class="q-pa-xs">
            <div class="resumen">
              <div>
                <div class="resumen__titulo">TOTAL A COBRAR</div>
                <div class="text-caption text-grey-7" style="line-height: 1.1">
                  {{ canasta.length }} productos · {{ unidadesTotal }} unidades
                </div>
                <div
                  v-if="verGanancias && canasta.length"
                  class="text-caption text-weight-bold"
                  :class="colorGanancia(gananciaTotal)"
                  style="line-height: 1.2"
                >
                  <q-icon name="trending_up" size="13px" /> Ganas Bs {{ monto(gananciaTotal) }}
                  <span v-if="total > 0" class="text-grey-7 text-weight-regular"
                    >({{ ((gananciaTotal / total) * 100).toFixed(1) }}%)</span
                  >
                  <q-tooltip>
                    Precio de venta menos el costo de compra de cada producto (el costo real sale
                    del lote que se descuenta).
                  </q-tooltip>
                </div>
              </div>
              <div class="resumen__monto"><small>Bs</small> {{ monto(total) }}</div>
            </div>
            <q-btn
              unelevated
              no-caps
              dense
              color="primary"
              icon="point_of_sale"
              label="Confirmar venta"
              class="full-width q-mt-xs q-py-xs"
              :disable="!canasta.length || invalidos.length > 0"
              @click="abrirCobro"
            />
          </div>
        </q-card>
      </div>
    </div>

    <!-- ELEGIR LOTE: el producto tiene varios lotes con stock -->
    <q-dialog v-model="eligiendoLote">
      <q-card v-if="loteDe" style="width: 440px; max-width: 95vw">
        <q-card-section class="row items-center no-wrap q-py-sm bg-primary text-white">
          <q-icon name="inventory_2" size="20px" class="q-mr-sm" />
          <div class="ellipsis">
            <div class="text-caption" style="line-height: 1">¿De qué lote vendes?</div>
            <div class="text-weight-bold ellipsis">{{ loteDe.producto.nombre }}</div>
          </div>
          <q-space />
          <q-btn icon="close" flat round dense v-close-popup />
        </q-card-section>
        <q-list separator>
          <q-item
            v-for="(l, n) in loteDe.lotes"
            :key="l.id"
            clickable
            v-close-popup
            :disable="quedaEnLote(l) <= 0"
            @click="agregarDeLote(loteDe.producto, loteDe.lotes, l)"
          >
            <q-item-section avatar>
              <q-avatar
                size="32px"
                :color="n === 0 ? 'orange-2' : 'grey-3'"
                :text-color="n === 0 ? 'orange-10' : 'grey-8'"
                icon="event"
              />
            </q-item-section>
            <q-item-section>
              <q-item-label class="text-weight-bold">Lote {{ l.lote || 'S/L' }}</q-item-label>
              <q-item-label caption>
                Vence {{ fecha(l.fecha_vencimiento) || 'sin fecha' }}
                <q-badge v-if="n === 0" color="orange-8" class="q-ml-xs">Vence primero</q-badge>
              </q-item-label>
            </q-item-section>
            <q-item-section side class="text-right">
              <q-item-label
                class="text-weight-bold"
                :class="quedaEnLote(l) > 0 ? 'text-positive' : 'text-grey-6'"
              >
                {{ quedaEnLote(l) }} disp.
              </q-item-label>
              <q-item-label v-if="cantidadDeLote(l.id)" caption>
                {{ cantidadDeLote(l.id) }} en canasta
              </q-item-label>
            </q-item-section>
          </q-item>
        </q-list>
      </q-card>
    </q-dialog>

    <!-- REALIZAR VENTA -->
    <q-dialog v-model="dialogo" persistent>
      <q-card style="width: 720px; max-width: 95vw">
        <q-card-section
          class="row items-center q-py-sm text-white"
          :style="{ background: sucursal.color.value }"
        >
          <q-icon name="point_of_sale" size="20px" class="q-mr-sm" />
          <span class="text-subtitle1 text-weight-bold">
            Realizar venta · {{ sucursal.nombre.value }}
          </span>
          <q-space />
          <q-btn icon="close" flat round dense :disable="guardando" v-close-popup />
        </q-card-section>
        <q-form @submit.prevent="guardar">
          <q-card-section>
            <div class="text-caption text-grey-7 q-mb-xs">Datos del cliente</div>
            <div class="row q-col-gutter-sm">
              <div class="col-12 col-sm-4">
                <q-input
                  v-model="cliente.ci_nit"
                  label="NIT / CI"
                  dense
                  outlined
                  autofocus
                  debounce="400"
                  :loading="buscandoCliente"
                  hint="0 = S/N"
                  @update:model-value="buscarCliente"
                  @focus="($event.target as HTMLInputElement).select()"
                />
              </div>
              <div class="col-12 col-sm-8">
                <q-input
                  v-model="cliente.nombre"
                  label="Nombre / razón social *"
                  dense
                  outlined
                  :readonly="esSN"
                  :hint="
                    esSN
                      ? 'Cliente por defecto'
                      : clienteEncontrado
                        ? 'Cliente registrado'
                        : 'Cliente nuevo: se registrará'
                  "
                  :rules="[(v) => !!v?.trim() || 'Requerido']"
                  style="text-transform: uppercase"
                />
              </div>
              <div v-if="!esSN" class="col-12">
                <q-input v-model="cliente.email" label="Email" type="email" dense outlined />
              </div>
            </div>
          </q-card-section>
          <q-separator />
          <q-card-section>
            <div class="row items-center q-col-gutter-sm">
              <div class="col-12 col-sm-5">
                <div class="text-caption text-grey-7">Total a pagar</div>
                <div class="text-h4 text-weight-bold text-primary">{{ bs(total) }}</div>
              </div>
              <div class="col-12 col-sm-7">
                <div class="text-caption text-grey-7 q-mb-xs">Método de pago</div>
                <q-btn-toggle
                  v-model="tipoPago"
                  spread
                  no-caps
                  unelevated
                  toggle-color="primary"
                  color="grey-2"
                  text-color="grey-8"
                  :options="[
                    { label: 'Efectivo', value: 'EFECTIVO', icon: 'payments' },
                    { label: 'QR', value: 'QR', icon: 'qr_code_2' },
                    { label: 'Mixto', value: 'MIXTO', icon: 'call_split' },
                  ]"
                />
              </div>

              <template v-if="tipoPago === 'EFECTIVO'">
                <div class="col-6">
                  <q-input
                    v-model.number="recibido"
                    type="number"
                    min="0"
                    step="0.1"
                    label="Efectivo recibido"
                    dense
                    outlined
                    prefix="Bs"
                  />
                </div>
                <div class="col-6">
                  <q-input
                    :model-value="recibido ? monto(cambio) : ''"
                    label="Cambio"
                    readonly
                    dense
                    outlined
                    prefix="Bs"
                    :bg-color="!recibido ? undefined : cambio < 0 ? 'red-1' : 'green-1'"
                  />
                </div>
              </template>

              <template v-if="tipoPago === 'MIXTO'">
                <div class="col-6">
                  <q-input
                    v-model.number="montoEfectivo"
                    type="number"
                    min="0"
                    step="0.1"
                    label="Monto efectivo"
                    dense
                    outlined
                    prefix="Bs"
                    @update:model-value="(v) => (montoQr = redondear(total - (Number(v) || 0)))"
                  >
                    <template #prepend><q-icon name="payments" color="positive" /></template>
                  </q-input>
                </div>
                <div class="col-6">
                  <q-input
                    v-model.number="montoQr"
                    type="number"
                    min="0"
                    step="0.1"
                    label="Monto QR"
                    dense
                    outlined
                    prefix="Bs"
                    @update:model-value="
                      (v) => (montoEfectivo = redondear(total - (Number(v) || 0)))
                    "
                  >
                    <template #prepend><q-icon name="qr_code_2" color="info" /></template>
                  </q-input>
                </div>
                <div
                  class="col-12 text-caption"
                  :class="mixtoValido ? 'text-grey-7' : 'text-negative'"
                >
                  La suma de efectivo y QR debe ser exactamente {{ bs(total) }} y ambos mayores a 0.
                </div>
              </template>
            </div>
          </q-card-section>
          <q-separator />
          <q-card-section class="row q-col-gutter-sm">
            <div class="col-12 q-pb-none">
              <q-checkbox v-model="imprimirRecibo" dense size="sm" label="Imprimir recibo" />
            </div>
            <div class="col-6">
              <q-btn
                type="submit"
                unelevated
                no-caps
                color="positive"
                icon="check_circle"
                label="Realizar venta"
                class="full-width"
                :loading="guardando"
                :disable="tipoPago === 'MIXTO' && !mixtoValido"
              />
            </div>
            <div class="col-6">
              <q-btn
                outline
                no-caps
                color="negative"
                icon="undo"
                label="Atrás"
                class="full-width"
                :disable="guardando"
                v-close-popup
              />
            </div>
          </q-card-section>
        </q-form>
      </q-card>
    </q-dialog>
  </q-page>
</template>

<script setup lang="ts">
import {
  computed,
  nextTick,
  onBeforeUnmount,
  onMounted,
  reactive,
  ref,
  useTemplateRef,
  watch,
} from 'vue';
import { useQuasar } from 'quasar';
import { api, mensajeError } from '@/boot/axios';
import { bs, fecha, imagenProductoUrl } from '@/utils/productos';
import type { DetalleCompra, Paginado, Producto } from '@/types/producto';
import type { DetalleVenta, TipoPago, Venta } from '@/types/venta';
import type { Cliente } from '@/types/cliente';
import ProductoFoto from '@/components/ProductoFoto.vue';
import ProductoRapidoDialog from '@/components/ProductoRapidoDialog.vue';
import { imprimirVenta } from '@/utils/ticket';
import { arrastraImagen, errorFoto, imagenSoltada, subirFotoProducto } from '@/utils/soltarImagen';
import { useRoute, useRouter } from 'vue-router';
import { useAuthStore } from '@/stores/auth';
import { useSucursal } from '@/utils/sucursal';

interface Item {
  uid: number; // clave del renglón: un producto puede ir en varios renglones (uno por lote)
  producto_id: number;
  nombre: string;
  unidad: string;
  imagen: string | null;
  stock: number;
  precio_venta: number; // editable al vender
  precio_lista: number; // el del catálogo
  precio_compra: number; // costo (para mostrar la ganancia)
  nuevo_precio: boolean; // guardar precio_venta como nuevo precio del producto
  cantidad: number;
  lotes: DetalleCompra[]; // lotes con stock (el que vence primero arriba)
  detalle_compra_id: number | null; // lote elegido; null = automático
}

let siguienteUid = 1;

const POR_PAGINA = 48;
const CI_SN = '0';

const $q = useQuasar();

// Productos
const buscar = ref<string | null>('');
// "Solo con stock": activo por defecto y se recuerda la elección
const soloConStock = ref(localStorage.getItem('soloConStockDuofarma') !== '0');
watch(soloConStock, (v) => localStorage.setItem('soloConStockDuofarma', v ? '1' : '0'));
// Por defecto se busca por nombre, marca o código (no por genérico)
const conGenerico = ref(false);
const productos = ref<Producto[]>([]);
const pagina = ref(1);
const paginas = ref(1);
const cargando = ref(false);
const fallidas = reactive(new Set<number>()); // fotos que no cargaron

// Canasta
const canasta = ref<Item[]>([]);

// Cobro
const dialogo = ref(false);
const guardando = ref(false);
const cliente = ref({ ci_nit: CI_SN, nombre: 'S/N', email: '' });
const clienteEncontrado = ref(false);
const buscandoCliente = ref(false);
const tipoPago = ref<TipoPago>('EFECTIVO');
const recibido = ref<number | null>(null);
const montoEfectivo = ref<number | null>(null);
const montoQr = ref<number | null>(null);

const redondear = (v: number) => Math.round(v * 100) / 100;

const route = useRoute();
const router = useRouter();
// Se vende en esta sucursal (la del menú o la del usuario) y de su stock
const sucursal = useSucursal();

// Recibo al cobrar (se recuerda la elección)
const imprimirRecibo = ref(localStorage.getItem('imprimirReciboDuofarma') !== '0');
watch(imprimirRecibo, (v) => localStorage.setItem('imprimirReciboDuofarma', v ? '1' : '0'));

// "Corregir venta": la anterior ya se anuló; aquí se recargan sus datos
const rehaciendo = ref<number | null>(null);
const clientePrevio = ref<{ ci_nit: string; nombre: string; email: string } | null>(null);
const pagoPrevio = ref<{ tipo: TipoPago; efectivo: number; qr: number } | null>(null);

async function cargarRehacer(id: number) {
  try {
    const { data } = await api.get<{ venta: Venta; detalles: DetalleVenta[] }>(`/ventas/${id}`);
    // Se junta por producto, lote y precio (cada renglón vuelve a su lote)
    const porProducto = new Map<
      string,
      { producto_id: number; lote_id: number | null; cantidad: number; precio: number }
    >();
    for (const d of data.detalles) {
      const clave = `${d.producto_id}-${d.detalle_compra_id ?? 0}-${d.precio_venta}`;
      const it = porProducto.get(clave);
      if (it) it.cantidad += d.cantidad;
      else
        porProducto.set(clave, {
          producto_id: d.producto_id,
          lote_id: d.detalle_compra_id,
          cantidad: d.cantidad,
          precio: d.precio_venta,
        });
    }
    // Datos actuales del producto (stock y precio de lista de hoy)
    const items = await Promise.all(
      [...porProducto.values()].map(async (x) => {
        const p = (
          await api.get<{ producto: Producto }>(`/productos/${x.producto_id}`, {
            params: sucursal.params.value,
          })
        ).data.producto;
        return {
          uid: siguienteUid++,
          producto_id: p.id,
          nombre: p.nombre,
          unidad: p.unidad,
          imagen: p.imagen,
          stock: p.stock,
          precio_venta: x.precio,
          precio_lista: p.precio_venta,
          precio_compra: p.precio_compra,
          // Al corregir una venta el precio viene de la venta anterior: no se
          // guarda como nuevo precio salvo que el usuario lo cambie
          nuevo_precio: false,
          cantidad: x.cantidad,
          lotes: [],
          detalle_compra_id: x.lote_id,
        } satisfies Item;
      }),
    );
    canasta.value = items;
    for (const it of canasta.value) void cargarLotes(it);
    const v = data.venta;
    const conCliente = v.cliente_ci_nit && v.cliente_ci_nit !== CI_SN;
    clientePrevio.value = conCliente
      ? { ci_nit: v.cliente_ci_nit!, nombre: v.cliente, email: '' }
      : null;
    pagoPrevio.value = { tipo: v.tipo_pago, efectivo: v.monto_efectivo, qr: v.monto_qr };
    rehaciendo.value = v.id;
  } catch (error) {
    avisar('negative', mensajeError(error, 'No se pudo cargar la venta a corregir'));
  }
}
const monto = (v: number) =>
  v.toLocaleString('es-BO', { minimumFractionDigits: 2, maximumFractionDigits: 2 });

const subtotal = (it: Item) =>
  redondear((Number(it.cantidad) || 0) * (Number(it.precio_venta) || 0));
const total = computed(() => redondear(canasta.value.reduce((s, it) => s + subtotal(it), 0)));
const unidadesTotal = computed(() =>
  canasta.value.reduce((s, it) => s + (Number(it.cantidad) || 0), 0),
);
const cantidadValida = (it: Item) => Number.isInteger(it.cantidad) && it.cantidad > 0;
const precioValido = (it: Item) =>
  typeof it.precio_venta === 'number' && Number.isFinite(it.precio_venta) && it.precio_venta >= 0;
const invalidos = computed(() =>
  canasta.value.filter((it) => !cantidadValida(it) || !precioValido(it)),
);
const cambio = computed(() => redondear((Number(recibido.value) || 0) - total.value));
const esSN = computed(
  () => cliente.value.ci_nit.trim() === '' || cliente.value.ci_nit.trim() === CI_SN,
);
const mixtoValido = computed(() => {
  const e = Number(montoEfectivo.value) || 0;
  const q = Number(montoQr.value) || 0;
  return e > 0 && q > 0 && Math.abs(e + q - total.value) < 0.005;
});

function avisar(tipo: 'positive' | 'negative' | 'warning', message: string) {
  $q.notify({ type: tipo, message, position: 'top', timeout: 2000 });
}

function claseStock(stock: number) {
  if (stock <= 0) return 'text-negative';
  if (stock <= 5) return 'text-orange-9';
  return 'text-positive';
}

async function cargar() {
  cargando.value = true;
  try {
    const { data } = await api.get<Paginado<Producto>>('/productos', {
      params: {
        buscar: buscar.value ?? '',
        activos: true,
        con_stock: soloConStock.value,
        generico: conGenerico.value,
        pagina: pagina.value,
        por_pagina: POR_PAGINA,
        ...sucursal.params.value,
      },
    });
    productos.value = data.data;
    paginas.value = Math.max(1, Math.ceil(data.total / data.por_pagina));
    // Refresca el stock de lo que ya está en la canasta
    for (const p of data.data) {
      for (const it of canasta.value) if (it.producto_id === p.id) it.stock = p.stock;
    }
  } catch (error) {
    avisar('negative', mensajeError(error));
  } finally {
    cargando.value = false;
  }
}

watch([buscar, soloConStock, conGenerico], () => {
  pagina.value = 1;
  void cargar();
});

// Otra sucursal desde el menú: el stock y los lotes de la canasta son los de ella
watch(sucursal.id, async () => {
  pagina.value = 1;
  void cargar();
  await Promise.all(
    canasta.value.map(async (it) => {
      it.lotes = [];
      it.detalle_compra_id = null;
      try {
        const { data } = await api.get<DetalleCompra[]>(`/ventas/lotes/${it.producto_id}`, {
          params: sucursal.params.value,
        });
        it.lotes = data;
        it.stock = data.reduce((s, l) => s + libre(l), 0);
        it.detalle_compra_id = data[0]?.id ?? null;
        loteCambiado(it);
      } catch {
        // Sin lotes se vende igual: el servidor descuenta del que vence primero
      }
    }),
  );
});

const enCanasta = (id: number) => canasta.value.some((it) => it.producto_id === id);
const cantidadEnCanasta = (id: number) =>
  canasta.value
    .filter((it) => it.producto_id === id)
    .reduce((s, it) => s + (Number(it.cantidad) || 0), 0);

// Clic en un producto:
//  · sin stock / sin lotes -> se agrega igual (el servidor lo vende sin lote)
//  · un solo lote          -> se agrega de ese lote
//  · varios lotes          -> se pregunta de qué lote se vende
async function agregar(p: Producto) {
  if (p.stock <= 0) {
    agregarDeLote(p, [], null);
    return;
  }
  let lotes: DetalleCompra[] = [];
  try {
    const { data } = await api.get<DetalleCompra[]>(`/ventas/lotes/${p.id}`, {
      params: sucursal.params.value,
    });
    lotes = data;
  } catch (error) {
    avisar('negative', mensajeError(error, 'No se pudieron cargar los lotes'));
  }
  if (lotes.length > 1) {
    loteDe.value = { producto: p, lotes };
    eligiendoLote.value = true;
  } else {
    agregarDeLote(p, lotes, lotes[0] ?? null);
  }
}

// Suma 1 al renglón de ese producto y lote, o crea el renglón
function agregarDeLote(p: Producto, lotes: DetalleCompra[], lote: DetalleCompra | null) {
  const loteId = lote?.id ?? null;
  const it = canasta.value.find((i) => i.producto_id === p.id && i.detalle_compra_id === loteId);
  if (it) {
    it.cantidad = (Number(it.cantidad) || 0) + 1;
    if (lotes.length) it.lotes = lotes;
    return;
  }
  canasta.value.push({
    uid: siguienteUid++,
    producto_id: p.id,
    nombre: p.nombre,
    unidad: p.unidad,
    imagen: p.imagen,
    stock: p.stock,
    precio_venta: p.precio_venta,
    precio_lista: p.precio_venta,
    // La ganancia se calcula con el costo del lote elegido
    precio_compra: lote?.precio_compra ?? p.precio_compra,
    nuevo_precio: false,
    cantidad: 1,
    lotes,
    detalle_compra_id: loteId,
  });
}

// ── Lotes ──
const eligiendoLote = ref(false);
const loteDe = ref<{ producto: Producto; lotes: DetalleCompra[] } | null>(null);
const libre = (l: DetalleCompra) => l.cantidad - l.cantidad_vendida;
const textoLote = (l: DetalleCompra) =>
  `${l.lote || 'S/L'} · vence ${fecha(l.fecha_vencimiento) || '—'} · ${libre(l)} disp.`;
const loteElegido = (it: Item) => it.lotes.find((l) => l.id === it.detalle_compra_id);
const cantidadDeLote = (loteId: number) =>
  canasta.value
    .filter((it) => it.detalle_compra_id === loteId)
    .reduce((s, it) => s + (Number(it.cantidad) || 0), 0);
// Lo que queda del lote descontando lo que ya está en la canasta
const quedaEnLote = (l: DetalleCompra) => libre(l) - cantidadDeLote(l.id);

// Al corregir una venta: trae los lotes para mostrar de cuál sale cada renglón
async function cargarLotes(it: Item) {
  try {
    const { data } = await api.get<DetalleCompra[]>(`/ventas/lotes/${it.producto_id}`, {
      params: sucursal.params.value,
    });
    it.lotes = data;
    // Si su lote ya no tiene stock, el servidor descuenta del que vence primero
    if (!data.some((l) => l.id === it.detalle_compra_id)) it.detalle_compra_id = null;
    loteCambiado(it);
  } catch {
    // Sin lotes se vende igual: el servidor descuenta del que vence primero
  }
}

// La ganancia se calcula con el costo del lote elegido
function loteCambiado(it: Item) {
  const l = loteElegido(it);
  if (l) it.precio_compra = l.precio_compra;
}

// ── Precio y ganancia al vender ──
const auth = useAuthStore();
const verGanancias = computed(() => auth.can('Ver Ganancias'));
const puedeCambiarPrecio = computed(() => auth.can('Editar Productos'));

// ── Arrastrar una imagen sobre una tarjeta cambia la foto del producto ──
// (soltar no agrega a la canasta: el drop no dispara el clic)
const soltandoSobre = ref<number | null>(null);
const subiendoFoto = reactive(new Set<number>());

function alArrastrar(e: DragEvent, p: Producto) {
  if (!puedeCambiarPrecio.value || !arrastraImagen(e)) return;
  e.preventDefault(); // permite soltar
  if (e.dataTransfer) e.dataTransfer.dropEffect = 'copy';
  soltandoSobre.value = p.id;
}

function alSalir(e: DragEvent, p: Producto) {
  const tarjeta = e.currentTarget as HTMLElement;
  if (e.relatedTarget instanceof Node && tarjeta.contains(e.relatedTarget)) return;
  if (soltandoSobre.value === p.id) soltandoSobre.value = null;
}

async function alSoltar(e: DragEvent, p: Producto) {
  soltandoSobre.value = null;
  if (!puedeCambiarPrecio.value || subiendoFoto.has(p.id)) return;
  subiendoFoto.add(p.id);
  try {
    const imagen = await subirFotoProducto(p.id, await imagenSoltada(e));
    p.imagen = imagen;
    fallidas.delete(p.id);
    const it = canasta.value.find((i) => i.producto_id === p.id);
    if (it) it.imagen = imagen;
    avisar('positive', `Foto actualizada: ${p.nombre}`);
  } catch (error) {
    avisar('negative', errorFoto(error));
  } finally {
    subiendoFoto.delete(p.id);
  }
}

// Producto rápido: se crea (o se elige uno parecido) y va directo a la canasta
const puedeCrearProducto = computed(() => auth.can('Crear Productos'));
const productoRapido = ref(false);
function alCrearProducto(p: Producto) {
  void agregar(p);
  avisar('positive', `${p.nombre} agregado a la canasta`);
}

const gananciaDe = (it: Item) =>
  redondear(
    ((Number(it.precio_venta) || 0) - (Number(it.precio_compra) || 0)) * (Number(it.cantidad) || 0),
  );
const gananciaTotal = computed(() =>
  redondear(canasta.value.reduce((s, it) => s + gananciaDe(it), 0)),
);
const colorGanancia = (g: number) =>
  g > 0 ? 'text-positive' : g < 0 ? 'text-negative' : 'text-grey-6';

// Si el usuario cambia el precio, se propone guardarlo como nuevo precio del producto
function precioCambiado(it: Item) {
  it.nuevo_precio = puedeCambiarPrecio.value && it.precio_venta !== it.precio_lista;
}

// Escribir el total del renglón calcula el precio unitario = total ÷ cantidad
function fijarSubtotal(it: Item, e: Event) {
  const input = e.target as HTMLInputElement;
  const escrito = Number(input.value);
  const cantidad = Number(it.cantidad) || 0;
  if (!Number.isFinite(escrito) || escrito < 0 || cantidad <= 0) {
    input.value = subtotal(it).toFixed(2);
    return;
  }
  it.precio_venta = redondear(escrito / cantidad);
  precioCambiado(it);
  const real = subtotal(it);
  input.value = real.toFixed(2);
  if (Math.abs(real - escrito) >= 0.005) {
    avisar(
      'warning',
      `Precio ${bs(it.precio_venta)} × ${cantidad} = ${bs(real)} (por redondeo a centavos)`,
    );
  }
}

function cambiar(it: Item, delta: number) {
  const nueva = (Number(it.cantidad) || 0) + delta;
  if (nueva <= 0) canasta.value.splice(canasta.value.indexOf(it), 1);
  else it.cantidad = nueva;
}

function vaciar() {
  $q.dialog({
    title: 'Vaciar canasta',
    message: '¿Quitar todos los productos de la canasta?',
    cancel: { label: 'Cancelar', flat: true, color: 'grey-7' },
    ok: { label: 'Vaciar', color: 'negative', unelevated: true },
  }).onOk(() => (canasta.value = []));
}

function abrirCobro() {
  cliente.value = { ci_nit: CI_SN, nombre: 'S/N', email: '' };
  clienteEncontrado.value = true;
  tipoPago.value = 'EFECTIVO';
  recibido.value = null;
  montoEfectivo.value = null;
  montoQr.value = null;
  // Corrigiendo una venta: vuelve con su cliente y su forma de pago
  if (rehaciendo.value) {
    if (clientePrevio.value) {
      cliente.value = { ...clientePrevio.value };
      void buscarCliente();
    }
    if (pagoPrevio.value) {
      tipoPago.value = pagoPrevio.value.tipo;
      if (pagoPrevio.value.tipo === 'MIXTO') {
        montoEfectivo.value = pagoPrevio.value.efectivo;
        montoQr.value = pagoPrevio.value.qr;
      }
    }
  }
  dialogo.value = true;
}

// Al escribir el NIT/CI: si ya existe, trae su nombre; si no, queda para registrar
async function buscarCliente() {
  const ci = cliente.value.ci_nit.trim();
  if (esSN.value) {
    cliente.value.nombre = 'S/N';
    cliente.value.email = '';
    clienteEncontrado.value = true;
    return;
  }
  if (cliente.value.nombre === 'S/N') cliente.value.nombre = '';
  buscandoCliente.value = true;
  try {
    const { data } = await api.get<Cliente[]>('/clientes', { params: { buscar: ci, limite: 5 } });
    const c = data.find((x) => x.ci_nit === ci);
    if (cliente.value.ci_nit.trim() !== ci) return; // ya escribió otra cosa
    clienteEncontrado.value = !!c;
    if (c) {
      cliente.value.nombre = c.nombre;
      cliente.value.email = c.email ?? '';
    }
  } catch (error) {
    avisar('negative', mensajeError(error));
  } finally {
    buscandoCliente.value = false;
  }
}

async function guardar() {
  if (tipoPago.value === 'MIXTO' && !mixtoValido.value) return;
  guardando.value = true;
  try {
    const { data } = await api.post<{ id: number; total: number; precios_actualizados?: number }>(
      '/ventas',
      {
        sucursal_id: sucursal.id.value || null,
        cliente_ci_nit: esSN.value ? CI_SN : cliente.value.ci_nit.trim(),
        cliente_nombre: esSN.value ? null : cliente.value.nombre,
        cliente_email: esSN.value ? null : cliente.value.email || null,
        tipo_pago: tipoPago.value,
        monto_efectivo: tipoPago.value === 'MIXTO' ? Number(montoEfectivo.value) : null,
        monto_qr: tipoPago.value === 'MIXTO' ? Number(montoQr.value) : null,
        detalles: canasta.value.map((it) => ({
          producto_id: it.producto_id,
          cantidad: Number(it.cantidad),
          precio_venta: redondear(Number(it.precio_venta)),
          actualizar_precio:
            puedeCambiarPrecio.value && it.nuevo_precio && it.precio_venta !== it.precio_lista,
          detalle_compra_id: it.detalle_compra_id,
        })),
      },
    );
    avisar('positive', `Venta #${data.id} registrada por ${bs(data.total)}`);
    if (data.precios_actualizados) {
      avisar(
        'positive',
        `${data.precios_actualizados} precio(s) actualizado(s) para las próximas ventas`,
      );
    }
    dialogo.value = false;
    canasta.value = [];
    if (rehaciendo.value) {
      rehaciendo.value = null;
      clientePrevio.value = null;
      pagoPrevio.value = null;
      void router.replace({ path: '/ventas/nueva', query: sucursal.query.value });
    }
    if (imprimirRecibo.value) {
      try {
        const r = await api.get<{ venta: Venta; detalles: DetalleVenta[] }>(`/ventas/${data.id}`);
        imprimirVenta(r.data.venta, r.data.detalles);
      } catch (error) {
        avisar('negative', mensajeError(error, 'La venta se guardó, pero no se pudo imprimir'));
      }
    }
    await cargar();
  } catch (error) {
    avisar('negative', mensajeError(error, 'Error al guardar la venta'));
  } finally {
    guardando.value = false;
  }
}

// ── Alto de la canasta (escritorio) ──
// Ocupa solo lo visible desde donde empieza hasta el borde de abajo, así el botón
// "Confirmar venta" siempre se ve aunque arriba estén la barra de sucursal o el aviso.
const canastaRef = useTemplateRef<{ $el: HTMLElement }>('canastaRef');
const altoCanasta = ref<number | null>(null);
const TOPE_STICKY = 59; // = top del sticky en el CSS
function medirCanasta() {
  const el = canastaRef.value?.$el;
  if (!el || window.innerWidth < 1024) {
    altoCanasta.value = null; // en celular manda el CSS
    return;
  }
  const arriba = Math.max(el.getBoundingClientRect().top, TOPE_STICKY);
  altoCanasta.value = Math.max(300, Math.floor(window.innerHeight - arriba - 4));
}
watch(rehaciendo, () => void nextTick(medirCanasta));

onMounted(() => {
  void cargar();
  const id = Number(route.query.rehacer);
  if (id > 0) void cargarRehacer(id);
  window.addEventListener('resize', medirCanasta);
  window.addEventListener('scroll', medirCanasta, { passive: true });
  void nextTick(medirCanasta);
});

onBeforeUnmount(() => {
  window.removeEventListener('resize', medirCanasta);
  window.removeEventListener('scroll', medirCanasta);
});
</script>

<style scoped>
.barra-sucursal {
  padding: 6px 12px;
  border-radius: 8px;
  color: #ffffff;
  box-shadow: 0 2px 6px rgba(0, 0, 0, 0.15);
}
.barra-sucursal__etiqueta {
  font-size: 12px;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  opacity: 0.9;
  margin-right: 8px;
}
.barra-sucursal__nombre {
  font-size: 18px;
  font-weight: 800;
  letter-spacing: 0.03em;
}
.barra-sucursal__nota {
  font-size: 12px;
  opacity: 0.85;
}
.producto {
  cursor: pointer;
  border-radius: 10px;
  border-color: var(--rosa-100);
  overflow: hidden;
  transition:
    transform 0.15s ease,
    box-shadow 0.15s ease;
  user-select: none;
}
.producto:hover {
  transform: translateY(-2px);
  box-shadow: 0 4px 12px rgba(125, 49, 80, 0.15);
}
.producto--soltar {
  outline: 3px dashed var(--q-primary);
  outline-offset: -3px;
  background: #fce4ec;
}
.producto__subiendo {
  position: absolute;
  inset: 0;
  z-index: 3;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(255, 255, 255, 0.75);
}
.producto--en-canasta {
  border: 2px solid #21ba45;
}
.grilla {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(112px, 1fr));
  gap: 4px;
}
.producto--sin-stock {
  border-color: #f3c4c4;
  background: #fff7f7;
}
.producto--sin-stock .producto__img img {
  opacity: 0.6;
}
.producto__img {
  position: relative;
  height: 96px;
  background: #fff;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 4px;
}
.producto__img img {
  max-width: 100%;
  max-height: 100%;
  object-fit: contain;
}
.producto__nombre {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  padding: 2px 3px;
  background: rgba(0, 0, 0, 0.6);
  color: #fff;
  font-size: 10.5px;
  line-height: 1.15;
  text-align: center;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.badge-sin-stock {
  position: absolute;
  top: 3px;
  left: 3px;
  font-size: 9px;
  font-weight: 700;
  padding: 1px 4px;
}
.badge-cantidad {
  position: absolute;
  top: 4px;
  right: 4px;
  font-size: 11px;
  font-weight: 700;
  padding: 2px 6px;
}
.producto__precio {
  text-align: center;
  padding-top: 2px;
  color: #7d3150;
  font-size: 14px;
  line-height: 1.1;
}
.producto__precio small {
  font-size: 11px;
}
.producto__stock {
  text-align: center;
  font-size: 10px;
  padding-bottom: 2px;
  font-weight: 600;
}
.canasta {
  border-radius: 10px;
  border-color: var(--rosa-100);
  display: flex;
  flex-direction: column;
  height: 420px;
}
/* En escritorio la canasta ocupa el alto de la pantalla y no crece al agregar */
@media (min-width: 1024px) {
  .canasta {
    position: sticky;
    top: 59px;
    height: calc(100vh - 63px);
  }
}
.canasta__lista {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
}
.renglon {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 3px 4px;
  border-bottom: 1px solid #f3e6ec;
}
.renglon--sin-stock {
  background: #fff7f7;
}
.renglon__info {
  flex: 1;
  min-width: 0;
  line-height: 1.15;
}
.renglon__nombre {
  font-size: 12px;
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.renglon__datos {
  font-size: 10.5px;
  color: #757575;
}
.precio {
  width: 62px;
}
.precio :deep(.q-field__control),
.precio :deep(.q-field__native) {
  height: 20px;
  min-height: 20px;
  padding: 0 3px;
  font-size: 11px;
}
.precio--cambiado :deep(.q-field__control) {
  background: #fff4d6;
}
.renglon__cantidad {
  display: flex;
  align-items: center;
}
.renglon__subtotal {
  width: 66px;
  text-align: right;
  font-size: 12px;
  font-weight: 700;
}
/* Total del renglón editable */
.subtotal-input {
  width: 100%;
  height: 24px;
  padding: 0 4px;
  border: 1px solid #e2c9d4;
  border-radius: 4px;
  background: #fdf7fa;
  font-size: 12px;
  font-weight: 700;
  text-align: right;
  outline: none;
}
.subtotal-input:focus {
  border-color: var(--q-primary);
  box-shadow: 0 0 0 2px rgba(194, 82, 127, 0.15);
}
.ganancia {
  font-size: 10.5px;
  line-height: 1.2;
}
.nuevo-precio {
  font-size: 10.5px;
  color: #7d3150;
}
.cantidad {
  width: 40px;
}
.lote-select {
  margin-top: 2px;
  max-width: 100%;
}
.lote-select :deep(.q-field__control),
.lote-select :deep(.q-field__native),
.lote-select :deep(.q-field__marginal) {
  height: 22px;
  min-height: 22px;
  font-size: 10.5px;
  padding: 0 3px;
}
.lote-unico {
  font-size: 10px;
  color: #757575;
}
.cantidad :deep(.q-field__control),
.cantidad :deep(.q-field__native) {
  height: 24px;
  min-height: 24px;
  padding: 0 2px;
  font-size: 12px;
}
.resumen {
  display: flex;
  align-items: center;
  justify-content: space-between;
  background: var(--rosa-50);
  border-radius: 8px;
  padding: 4px 8px;
}
.resumen__titulo {
  font-weight: 700;
  color: #7d3150;
}
.resumen__monto {
  font-size: 22px;
  font-weight: 800;
  color: var(--q-primary);
}
.resumen__monto small {
  font-size: 14px;
}
</style>
