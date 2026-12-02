<template>
  <q-page class="q-pa-sm">
    <!-- Barra superior compacta -->
    <div class="row items-center q-gutter-xs q-mb-xs no-wrap-md">
      <div class="text-subtitle1 text-weight-bold q-mr-sm">
        Productos ·
        <span class="text-weight-bold" :style="{ color: sucursal.color.value }">{{
          sucursal.nombre.value
        }}</span>
        <span class="text-caption text-grey-7">({{ paginacion.rowsNumber }})</span>
      </div>
      <q-input
        v-model="buscar"
        placeholder="Nombre, genérico, marca o código…"
        dense
        outlined
        clearable
        debounce="300"
        bg-color="white"
        class="buscador"
      >
        <template #prepend><q-icon name="search" size="18px" /></template>
      </q-input>
      <template v-if="!verEliminados">
        <q-toggle v-model="soloActivos" label="Activos" dense size="sm" />
        <q-toggle v-model="conStock" label="Con stock" dense size="sm" />
      </template>
      <q-space />
      <q-btn
        v-if="auth.can('Eliminar Productos')"
        flat
        dense
        no-caps
        size="sm"
        color="secondary"
        :icon="verEliminados ? 'inventory_2' : 'delete_sweep'"
        :label="verEliminados ? 'Ver productos' : 'Eliminados'"
        @click="verEliminados = !verEliminados"
      />
      <q-btn
        v-if="hayFiltros || orden.columna"
        flat
        dense
        no-caps
        size="sm"
        color="negative"
        icon="filter_alt_off"
        label="Quitar filtros"
        @click="quitarFiltros"
      />
      <!-- Qué precios se ven (también en el Excel) -->
      <div class="ver-precios row items-center no-wrap">
        <q-checkbox v-model="verCompra" dense size="xs" label="P. compra" />
        <q-checkbox v-model="verVenta" dense size="xs" label="P. venta" class="q-ml-sm" />
        <q-tooltip>Mostrar u ocultar precios (y ganancia) en la tabla y el Excel</q-tooltip>
      </div>
      <q-btn flat dense no-caps size="sm" color="primary" icon="view_column" label="Columnas">
        <q-tooltip>Elegir qué columnas se ven (también en el Excel)</q-tooltip>
        <q-menu anchor="bottom right" self="top right">
          <q-list dense style="min-width: 200px" class="q-py-xs">
            <q-item
              v-for="o in OPCIONALES"
              :key="o.name"
              clickable
              @click="alternarColumna(o.name)"
            >
              <q-item-section side>
                <q-checkbox
                  :model-value="opcionalesVisibles.includes(o.name)"
                  dense
                  size="xs"
                  @update:model-value="alternarColumna(o.name)"
                />
              </q-item-section>
              <q-item-section>{{ o.label }}</q-item-section>
            </q-item>
            <q-separator class="q-my-xs" />
            <q-item clickable @click="opcionalesVisibles = OPCIONALES.map((o) => o.name)">
              <q-item-section class="text-primary">Mostrar todas</q-item-section>
            </q-item>
            <q-item clickable @click="opcionalesVisibles = [...OPCIONALES_POR_DEFECTO]">
              <q-item-section class="text-grey-8">Restablecer</q-item-section>
            </q-item>
          </q-list>
        </q-menu>
      </q-btn>
      <q-btn
        flat
        dense
        no-caps
        size="sm"
        color="positive"
        icon="table_view"
        label="Excel"
        :loading="exportando"
        @click="exportarExcel"
      >
        <q-tooltip>Reporte en Excel de todos los productos con los filtros actuales</q-tooltip>
      </q-btn>
      <q-btn flat round dense size="sm" color="grey-7" icon="refresh" @click="recargar">
        <q-tooltip>Actualizar</q-tooltip>
      </q-btn>
      <q-btn
        v-if="auth.can('Crear Productos') && !verEliminados"
        unelevated
        dense
        no-caps
        size="sm"
        color="primary"
        icon="add"
        label="Nuevo"
        class="q-px-sm"
        @click="abrirNuevo"
      />
    </div>

    <q-table
      v-model:pagination="paginacion"
      :rows="productos"
      :columns="columnas"
      :visible-columns="columnasVisibles"
      row-key="id"
      flat
      bordered
      dense
      class="tabla tabla-fija"
      table-header-class="tabla-header"
      :rows-per-page-options="[15, 25, 50, 100]"
      :loading="cargando"
      no-data-label="No hay productos"
      separator="cell"
      @request="alPedir"
    >
      <!-- Encabezados con autofiltro (como Excel) -->
      <template #header-cell="props">
        <q-th :props="props" class="th-filtro">
          <FiltroColumna
            v-if="filtrables[props.col.name]"
            :titulo="props.col.label"
            :tipo="filtrables[props.col.name]!"
            :texto="filtros.textos[props.col.name] ?? ''"
            :rango="filtros.rangos[props.col.name]"
            :seleccion="filtros.unidades"
            :opciones="unidades"
            :orden="orden.columna === props.col.name ? (orden.desc ? 'desc' : 'asc') : null"
            :derecha="props.col.align === 'right'"
            @update:texto="(v) => (filtros.textos[props.col.name] = v)"
            @update:rango="(v) => (filtros.rangos[props.col.name] = v)"
            @update:seleccion="(v) => (filtros.unidades = v)"
            @ordenar="(d) => ordenar(props.col.name, d)"
            @limpiar="limpiarFiltro(props.col.name)"
          />
          <template v-else>{{ props.col.label }}</template>
        </q-th>
      </template>

      <!-- Foto + nombre -->
      <template #body-cell-nombre="props">
        <!-- Arrastrar una imagen aquí cambia la foto del producto -->
        <q-td
          :props="props"
          class="celda-producto"
          :class="{ 'celda-producto--soltar': arrastrandoSobre === props.row.id }"
          @dragover="(e: DragEvent) => alArrastrar(e, props.row)"
          @dragleave="(e: DragEvent) => alSalir(e, props.row)"
          @drop="(e: DragEvent) => alSoltar(e, props.row)"
        >
          <div class="row items-center no-wrap">
            <div
              class="foto-celda q-mr-sm"
              :class="{ 'cursor-pointer': props.row.imagen }"
              @click="verFoto(props.row)"
            >
              <ProductoFoto :imagen="props.row.imagen" size="26px" />
              <q-tooltip v-if="props.row.imagen"
                >Ver foto (o arrastra una imagen para cambiarla)</q-tooltip
              >
              <div v-if="subiendo.has(props.row.id)" class="foto-celda__cargando">
                <q-spinner size="16px" color="primary" />
              </div>
            </div>
            <div class="nombre ellipsis" :title="props.row.nombre">
              {{ props.row.nombre }}
              <q-badge v-if="!props.row.activo" color="grey-5" class="q-ml-xs">INACTIVO</q-badge>
            </div>
          </div>
        </q-td>
      </template>

      <!-- Precios editables con un clic -->
      <template #body-cell-precio_compra="props">
        <q-td :props="props" :class="{ editable: puedeEditar }">
          {{ props.row.precio_compra.toFixed(2) }}
          <q-popup-edit
            v-if="puedeEditar"
            #default="scope"
            :model-value="props.row.precio_compra"
            auto-save
            @save="(v: number) => guardarPrecio(props.row, 'precio_compra', v)"
          >
            <q-input
              v-model.number="scope.value"
              type="number"
              step="0.01"
              min="0"
              dense
              autofocus
              label="Precio compra"
              @keyup.enter="scope.set"
            />
          </q-popup-edit>
        </q-td>
      </template>
      <template #body-cell-precio_venta="props">
        <q-td
          :props="props"
          class="text-weight-bold text-primary"
          :class="{ editable: puedeEditar }"
        >
          {{ props.row.precio_venta.toFixed(2) }}
          <q-popup-edit
            v-if="puedeEditar"
            #default="scope"
            :model-value="props.row.precio_venta"
            auto-save
            @save="(v: number) => guardarPrecio(props.row, 'precio_venta', v)"
          >
            <q-input
              v-model.number="scope.value"
              type="number"
              step="0.01"
              min="0"
              dense
              autofocus
              label="Precio venta"
              @keyup.enter="scope.set"
            />
          </q-popup-edit>
        </q-td>
      </template>

      <template #body-cell-ganancia="props">
        <q-td :props="props" :class="colorGanancia(props.row)">
          {{ ganancia(props.row).toFixed(2) }}
        </q-td>
      </template>
      <template #body-cell-porcentaje="props">
        <q-td :props="props">
          <span class="porcentaje" :class="colorGanancia(props.row)">
            {{ textoPorcentaje(props.row) }}
          </span>
        </q-td>
      </template>

      <template #body-cell-stock="props">
        <q-td :props="props" class="cursor-pointer" @click="verLotes(props.row)">
          <span class="stock" :class="props.row.stock > 0 ? 'stock--si' : 'stock--no'">
            {{ props.row.stock }}
          </span>
          <q-tooltip>
            Comprado {{ props.row.cantidad_comprada }} · Vendido {{ props.row.cantidad_vendida }}
          </q-tooltip>
        </q-td>
      </template>

      <template #body-cell-estado="props">
        <q-td :props="props">
          <q-badge
            rounded
            :color="props.row.deleted_at ? 'grey-6' : props.row.activo ? 'green-1' : 'grey-3'"
            :text-color="props.row.deleted_at ? 'white' : props.row.activo ? 'positive' : 'grey-8'"
            :label="props.row.deleted_at ? 'Eliminado' : props.row.activo ? 'Activo' : 'Inactivo'"
          />
        </q-td>
      </template>

      <template #body-cell-acciones="props">
        <q-td :props="props">
          <BtnOpciones :acciones="accionesDe(props.row)" />
        </q-td>
      </template>
    </q-table>

    <!-- Diálogo: crear / editar -->
    <q-dialog v-model="dialogo" persistent :maximized="$q.screen.lt.sm">
      <q-card class="dialogo-card">
        <q-card-section class="row items-center q-py-xs bg-primary text-white">
          <q-icon :name="form.id ? 'edit' : 'add'" size="18px" class="q-mr-sm" />
          <span class="text-subtitle2 text-weight-bold">{{
            form.id ? 'Editar producto' : 'Nuevo producto'
          }}</span>
          <q-space />
          <q-btn icon="close" flat round dense size="sm" @click="dialogo = false" />
        </q-card-section>

        <q-card-section class="dialogo-body q-pa-sm">
          <q-form @submit.prevent="guardar">
            <div class="row q-col-gutter-sm items-start">
              <!-- Foto -->
              <div class="col-12 col-sm-auto column items-center">
                <div
                  class="foto"
                  :class="{ 'foto--soltar': soltandoEnForm }"
                  @click="inputFoto?.click()"
                  @dragover.prevent="soltandoEnForm = true"
                  @dragleave="soltandoEnForm = false"
                  @drop.prevent.stop="soltarEnForm"
                >
                  <ProductoFoto
                    :imagen="quitarFoto ? null : form.imagen"
                    :preview="fotoPreview"
                    size="110px"
                  />
                  <div class="foto__overlay">
                    <q-icon name="photo_camera" size="24px" color="white" />
                  </div>
                </div>
                <input
                  ref="inputFoto"
                  type="file"
                  accept="image/*"
                  class="hidden"
                  @change="elegirFoto"
                />
                <q-btn
                  v-if="fotoPreview || (form.imagen && !quitarFoto)"
                  flat
                  dense
                  no-caps
                  size="sm"
                  color="negative"
                  icon="delete"
                  label="Quitar foto"
                  @click="borrarFoto"
                />
                <div v-else class="text-caption text-grey-6 text-center">
                  Clic o arrastra<br />una imagen
                </div>
              </div>

              <!-- Datos -->
              <div class="col">
                <div class="row q-col-gutter-xs">
                  <div class="col-12">
                    <q-input
                      v-model="form.nombre"
                      label="Nombre *"
                      dense
                      outlined
                      hide-bottom-space
                      :rules="[(v) => !!v?.trim() || 'Requerido']"
                    />
                  </div>
                  <div class="col-6">
                    <q-input v-model="form.nombre_comun" label="Genérico" dense outlined />
                  </div>
                  <div class="col-6">
                    <q-input v-model="form.codigo" label="Código de barras" dense outlined />
                  </div>
                  <div class="col-6">
                    <q-select
                      v-model="form.unidad"
                      :options="unidades"
                      label="Unidad *"
                      dense
                      outlined
                      use-input
                      new-value-mode="add-unique"
                      hide-dropdown-icon
                      input-debounce="0"
                      @new-value="(v: string, done: (val: string) => void) => done(v.toUpperCase())"
                    />
                  </div>
                  <div class="col-6">
                    <q-input v-model="form.marca" label="Marca / laboratorio" dense outlined />
                  </div>
                </div>
              </div>
            </div>

            <!-- Precios con ganancia -->
            <div class="precios row q-col-gutter-xs items-center q-mt-xs">
              <div class="col-6 col-sm-3">
                <q-input
                  v-model.number="form.precio_compra"
                  label="Precio compra"
                  type="number"
                  step="0.01"
                  min="0"
                  dense
                  outlined
                  bg-color="white"
                  prefix="Bs"
                />
              </div>
              <div class="col-6 col-sm-3">
                <q-input
                  v-model.number="form.precio_venta"
                  label="Precio venta"
                  type="number"
                  step="0.01"
                  min="0"
                  dense
                  outlined
                  bg-color="white"
                  prefix="Bs"
                />
              </div>
              <div class="col-6 col-sm-3 text-center">
                <div class="text-caption text-grey-7">Ganancia</div>
                <div
                  class="text-weight-bold"
                  :class="gananciaForm >= 0 ? 'text-positive' : 'text-negative'"
                >
                  Bs {{ gananciaForm.toFixed(2) }}
                </div>
              </div>
              <div class="col-6 col-sm-3 text-center">
                <div class="text-caption text-grey-7">% ganancia</div>
                <div
                  class="text-weight-bold"
                  :class="gananciaForm >= 0 ? 'text-positive' : 'text-negative'"
                >
                  {{ porcentajeForm }}
                </div>
              </div>
            </div>

            <q-expansion-item
              dense
              dense-toggle
              icon="tune"
              label="Más datos (composición, distribuidora, registro…)"
              header-class="text-grey-8 q-px-none"
              class="q-mt-xs"
            >
              <div class="row q-col-gutter-xs q-pt-xs">
                <div class="col-12 col-sm-6">
                  <q-input v-model="form.composicion" label="Composición" dense outlined />
                </div>
                <div class="col-12 col-sm-6">
                  <q-input v-model="form.distribuidora" label="Distribuidora" dense outlined />
                </div>
                <div class="col-6">
                  <q-input
                    v-model="form.registro_sanitario"
                    label="Registro sanitario"
                    dense
                    outlined
                  />
                </div>
                <div class="col-6">
                  <q-input v-model="form.pais_origen" label="País de origen" dense outlined />
                </div>
                <div class="col-12">
                  <q-input
                    v-model="form.descripcion"
                    label="Descripción"
                    type="textarea"
                    autogrow
                    dense
                    outlined
                  />
                </div>
              </div>
            </q-expansion-item>

            <div class="row items-center q-mt-sm">
              <q-toggle v-model="form.activo" label="Activo" dense size="sm" />
              <span class="text-caption text-grey-6 q-ml-md">
                <q-icon name="info" /> La cantidad entra por compras
              </span>
              <q-space />
              <q-btn flat dense no-caps color="grey-7" label="Cancelar" @click="dialogo = false" />
              <q-btn
                type="submit"
                unelevated
                dense
                no-caps
                color="primary"
                icon="save"
                class="q-px-sm q-ml-sm"
                :label="form.id ? 'Guardar' : 'Crear'"
                :loading="guardando"
              />
            </div>
          </q-form>
        </q-card-section>
      </q-card>
    </q-dialog>

    <!-- Diálogo: stock por compra (lotes) -->
    <q-dialog v-model="dialogoLotes">
      <q-card class="dialogo-card">
        <q-card-section class="row items-center q-py-xs bg-primary text-white">
          <q-icon name="inventory" size="18px" class="q-mr-sm" />
          <div class="column" style="min-width: 0">
            <span class="text-subtitle2 text-weight-bold">Stock por compra</span>
            <span class="text-caption ellipsis">{{ lotesDe?.nombre }}</span>
          </div>
          <q-space />
          <q-btn icon="close" flat round dense size="sm" v-close-popup />
        </q-card-section>
        <q-card-section class="q-pa-sm">
          <div class="row text-center q-mb-sm resumen-lotes">
            <div class="col">
              <div class="text-caption text-grey-7">Comprado</div>
              <div class="text-subtitle1 text-weight-bold">
                {{ lotesDe?.cantidad_comprada ?? 0 }}
              </div>
            </div>
            <div class="col">
              <div class="text-caption text-grey-7">Vendido</div>
              <div class="text-subtitle1 text-weight-bold">
                {{ lotesDe?.cantidad_vendida ?? 0 }}
              </div>
            </div>
            <div class="col">
              <div class="text-caption text-grey-7">Stock</div>
              <div class="text-subtitle1 text-weight-bold text-positive">
                {{ lotesDe?.stock ?? 0 }}
              </div>
            </div>
          </div>
          <q-table
            :rows="lotes"
            :columns="columnasLotes"
            row-key="id"
            flat
            bordered
            dense
            class="tabla"
            table-header-class="tabla-header"
            :rows-per-page-options="[0]"
            hide-bottom
            :loading="cargandoLotes"
            no-data-label="Sin compras registradas"
          />
        </q-card-section>
      </q-card>
    </q-dialog>

    <!-- Foto en grande -->
    <q-dialog v-model="fotoAbierta">
      <q-card v-if="fotoDe" class="foto-grande">
        <q-card-section class="row items-center no-wrap q-py-xs bg-primary text-white">
          <span class="text-subtitle2 text-weight-bold ellipsis">{{ fotoDe.nombre }}</span>
          <q-space />
          <span class="q-mx-sm text-weight-bold">{{ bs(fotoDe.precio_venta) }}</span>
          <q-btn icon="close" flat round dense size="sm" v-close-popup />
        </q-card-section>
        <div class="foto-grande__img">
          <img :src="imagenProductoUrl(fotoDe.imagen) ?? ''" :alt="fotoDe.nombre" />
        </div>
      </q-card>
    </q-dialog>

    <!-- Historial: cuándo se compró y cuándo se vendió -->
    <HistorialProducto
      v-model="historialAbierto"
      :producto="historialDe"
      :tab-inicial="historialTab"
    />
  </q-page>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from 'vue';
import { useQuasar, type QTableColumn, type QTableProps } from 'quasar';
import { api, mensajeError } from '@/boot/axios';
import { useAuthStore } from '@/stores/auth';
import { useRouter } from 'vue-router';
import { bs, fecha, gananciaDe, imagenProductoUrl, porcentajeDe } from '@/utils/productos';
import { arrastraImagen, errorFoto, imagenSoltada, subirFotoProducto } from '@/utils/soltarImagen';
import type { DetalleCompra, Paginado, Producto } from '@/types/producto';
import ProductoFoto from '@/components/ProductoFoto.vue';
import BtnOpciones, { type Accion } from '@/components/BtnOpciones.vue';
import FiltroColumna, { type Rango } from '@/components/FiltroColumna.vue';
import { exportarProductos } from '@/utils/excelProductos';
import HistorialProducto from '@/components/HistorialProducto.vue';
import { useSucursal } from '@/utils/sucursal';

interface Formulario {
  id: number | null;
  codigo: string;
  nombre: string;
  nombre_comun: string;
  composicion: string;
  marca: string;
  distribuidora: string;
  unidad: string;
  registro_sanitario: string;
  pais_origen: string;
  descripcion: string;
  precio_compra: number;
  precio_venta: number;
  activo: boolean;
  imagen: string | null;
}

const $q = useQuasar();
const auth = useAuthStore();
const router = useRouter();
// Stock de la sucursal elegida en el menú (por defecto la del usuario)
const sucursal = useSucursal();

const productos = ref<Producto[]>([]);
const buscar = ref<string | null>('');
const soloActivos = ref(true);
const conStock = ref(false);
const verEliminados = ref(false);
const cargando = ref(false);
// 15 por página (se recuerda si el usuario elige otra cantidad)
const paginacion = ref({
  page: 1,
  rowsPerPage: Number(localStorage.getItem('productosPorPaginaDuofarma')) || 15,
  rowsNumber: 0,
});
watch(
  () => paginacion.value.rowsPerPage,
  (v) => localStorage.setItem('productosPorPaginaDuofarma', String(v)),
);

const puedeEditar = computed(() => auth.can('Editar Productos') && !verEliminados.value);

const unidades = ref<string[]>([]);
const dialogo = ref(false);
const guardando = ref(false);
const form = ref<Formulario>(formularioVacio());

const inputFoto = ref<HTMLInputElement | null>(null);
const fotoArchivo = ref<File | null>(null);
const fotoPreview = ref<string | null>(null);
const quitarFoto = ref(false);

const dialogoLotes = ref(false);
const lotesDe = ref<Producto | null>(null);
const lotes = ref<DetalleCompra[]>([]);
const cargandoLotes = ref(false);

// Opciones a la izquierda; el resto como columnas de una hoja de cálculo
const columnas: QTableColumn<Producto>[] = [
  { name: 'acciones', label: '', field: 'id', align: 'left' },
  { name: 'codigo', label: 'Código', field: 'codigo', align: 'left' },
  {
    name: 'nombre',
    label: 'Producto',
    field: 'nombre',
    align: 'left',
    headerClasses: 'col-producto',
  },
  {
    name: 'nombre_comun',
    label: 'Genérico',
    field: 'nombre_comun',
    align: 'left',
    classes: 'corta',
  },
  { name: 'marca', label: 'Marca', field: 'marca', align: 'left', classes: 'corta' },
  {
    name: 'distribuidora',
    label: 'Distribuidora',
    field: 'distribuidora',
    align: 'left',
    classes: 'corta',
  },
  {
    name: 'composicion',
    label: 'Composición',
    field: 'composicion',
    align: 'left',
    classes: 'corta',
  },
  {
    name: 'registro_sanitario',
    label: 'Reg. sanitario',
    field: 'registro_sanitario',
    align: 'left',
  },
  { name: 'pais_origen', label: 'País', field: 'pais_origen', align: 'left' },
  { name: 'unidad', label: 'Unidad', field: 'unidad', align: 'left' },
  { name: 'precio_compra', label: 'P. compra', field: 'precio_compra', align: 'right' },
  { name: 'precio_venta', label: 'P. venta', field: 'precio_venta', align: 'right' },
  {
    name: 'ganancia',
    label: 'Ganancia',
    field: (r) => gananciaDe(r.precio_compra, r.precio_venta),
    align: 'right',
  },
  { name: 'porcentaje', label: '%', field: 'precio_venta', align: 'right' },
  { name: 'stock', label: 'Stock', field: 'stock', align: 'right' },
  { name: 'comprado', label: 'Comprado', field: 'cantidad_comprada', align: 'right' },
  { name: 'vendido', label: 'Vendido', field: 'cantidad_vendida', align: 'right' },
  { name: 'estado', label: 'Estado', field: 'activo', align: 'center' },
];

// ── Columnas que se pueden mostrar u ocultar (los precios van con sus casillas) ──
const OPCIONALES: { name: string; label: string }[] = [
  { name: 'codigo', label: 'Código' },
  { name: 'nombre_comun', label: 'Genérico' },
  { name: 'marca', label: 'Marca' },
  { name: 'distribuidora', label: 'Distribuidora' },
  { name: 'composicion', label: 'Composición' },
  { name: 'registro_sanitario', label: 'Registro sanitario' },
  { name: 'pais_origen', label: 'País de origen' },
  { name: 'unidad', label: 'Unidad' },
  { name: 'stock', label: 'Stock' },
  { name: 'comprado', label: 'Comprado' },
  { name: 'vendido', label: 'Vendido' },
  { name: 'estado', label: 'Estado' },
];
const OPCIONALES_POR_DEFECTO = [
  'codigo',
  'nombre_comun',
  'marca',
  'distribuidora',
  'unidad',
  'stock',
  'estado',
];
function leerOpcionales(): string[] {
  try {
    const guardadas: unknown = JSON.parse(localStorage.getItem('columnasProductosDuofarma') ?? '');
    if (Array.isArray(guardadas)) return guardadas.filter((c) => typeof c === 'string');
  } catch {
    // sin elección guardada
  }
  return [...OPCIONALES_POR_DEFECTO];
}
const opcionalesVisibles = ref<string[]>(leerOpcionales());
watch(
  opcionalesVisibles,
  (v) => localStorage.setItem('columnasProductosDuofarma', JSON.stringify(v)),
  {
    deep: true,
  },
);
function alternarColumna(name: string) {
  const i = opcionalesVisibles.value.indexOf(name);
  if (i >= 0) opcionalesVisibles.value.splice(i, 1);
  else opcionalesVisibles.value.push(name);
}

// ── Ver precios: se recuerda la elección ──
const verCompra = ref(localStorage.getItem('verCompraDuofarma') !== '0');
const verVenta = ref(localStorage.getItem('verVentaDuofarma') !== '0');
watch(verCompra, (v) => localStorage.setItem('verCompraDuofarma', v ? '1' : '0'));
watch(verVenta, (v) => localStorage.setItem('verVentaDuofarma', v ? '1' : '0'));
// La ganancia y el % necesitan los dos precios
const columnasVisibles = computed(() =>
  columnas
    .map((c) => c.name)
    .filter((n) => {
      if (n === 'precio_compra') return verCompra.value;
      if (n === 'precio_venta') return verVenta.value;
      if (n === 'ganancia' || n === 'porcentaje') return verCompra.value && verVenta.value;
      if (OPCIONALES.some((o) => o.name === n)) return opcionalesVisibles.value.includes(n);
      return true;
    }),
);

// ── Reporte Excel: todo lo filtrado (no solo la página) ──
const exportando = ref(false);
async function exportarExcel() {
  exportando.value = true;
  try {
    const { data } = await api.get<Paginado<Producto>>('/productos', {
      params: {
        buscar: buscar.value ?? '',
        pagina: 1,
        por_pagina: 20000,
        exportar: true,
        eliminados: verEliminados.value,
        activos: !verEliminados.value && soloActivos.value,
        con_stock: !verEliminados.value && conStock.value,
        ...parametrosFiltro(),
        ...sucursal.params.value,
      },
    });
    if (!data.data.length) {
      avisar('negative', 'No hay productos para exportar con esos filtros');
      return;
    }
    await exportarProductos(data.data, {
      verCompra: verCompra.value,
      verVenta: verVenta.value,
      extras: opcionalesVisibles.value,
      filtros: describirFiltros(),
      usuario: auth.user?.nombre ?? '',
    });
    avisar('positive', `Excel generado con ${data.data.length} productos`);
  } catch (error) {
    avisar('negative', mensajeError(error, 'No se pudo generar el Excel'));
  } finally {
    exportando.value = false;
  }
}

// Texto con los filtros aplicados (va en el encabezado del Excel)
function describirFiltros(): string {
  const partes: string[] = [`Sucursal: ${sucursal.nombre.value}`];
  if (verEliminados.value) partes.push('Eliminados');
  else {
    if (soloActivos.value) partes.push('Solo activos');
    if (conStock.value) partes.push('Con stock');
  }
  if (buscar.value) partes.push(`Búsqueda: "${buscar.value}"`);
  const titulo = (col: string) => columnas.find((c) => c.name === col)?.label ?? col;
  for (const [col, texto] of Object.entries(filtros.value.textos)) {
    if (texto.trim()) partes.push(`${titulo(col)} contiene "${texto.trim()}"`);
  }
  for (const [col, r] of Object.entries(filtros.value.rangos)) {
    if (r.min !== null && r.max !== null) partes.push(`${titulo(col)} entre ${r.min} y ${r.max}`);
    else if (r.min !== null) partes.push(`${titulo(col)} ≥ ${r.min}`);
    else if (r.max !== null) partes.push(`${titulo(col)} ≤ ${r.max}`);
  }
  if (filtros.value.unidades.length) partes.push(`Unidad: ${filtros.value.unidades.join(', ')}`);
  return partes.join(' · ') || 'Todos los productos';
}

// ── Autofiltro por columna (se aplica en el servidor) ──
type TipoFiltro = 'texto' | 'numero' | 'lista';
const filtrables: Record<string, TipoFiltro> = {
  codigo: 'texto',
  nombre: 'texto',
  nombre_comun: 'texto',
  marca: 'texto',
  unidad: 'lista',
  precio_compra: 'numero',
  precio_venta: 'numero',
  ganancia: 'numero',
  stock: 'numero',
};
const COLUMNAS_NUMERO = ['precio_compra', 'precio_venta', 'ganancia', 'stock'];

function filtrosVacios() {
  return {
    textos: {} as Record<string, string>,
    rangos: Object.fromEntries(COLUMNAS_NUMERO.map((c) => [c, { min: null, max: null }])) as Record<
      string,
      Rango
    >,
    unidades: [] as string[],
  };
}
const filtros = ref(filtrosVacios());
const orden = ref<{ columna: string | null; desc: boolean }>({ columna: null, desc: false });

const hayFiltros = computed(
  () =>
    Object.values(filtros.value.textos).some((t) => t.trim()) ||
    Object.values(filtros.value.rangos).some((r) => r.min !== null || r.max !== null) ||
    filtros.value.unidades.length > 0,
);

// Parámetros para la API: f_<col>=texto · min_<col> / max_<col> · unidades=A,B
function parametrosFiltro() {
  const p: Record<string, string | number | boolean> = {};
  for (const [col, texto] of Object.entries(filtros.value.textos)) {
    if (texto.trim()) p[`f_${col}`] = texto.trim();
  }
  for (const [col, r] of Object.entries(filtros.value.rangos)) {
    if (r.min !== null) p[`min_${col}`] = r.min;
    if (r.max !== null) p[`max_${col}`] = r.max;
  }
  if (filtros.value.unidades.length) p.unidades = filtros.value.unidades.join(',');
  if (orden.value.columna) {
    p.orden = orden.value.columna;
    p.desc = orden.value.desc;
  }
  return p;
}

function ordenar(columna: string, direccion: 'asc' | 'desc') {
  orden.value = { columna, desc: direccion === 'desc' };
}

function limpiarFiltro(columna: string) {
  if (columna === 'unidad') filtros.value.unidades = [];
  else if (COLUMNAS_NUMERO.includes(columna))
    filtros.value.rangos[columna] = { min: null, max: null };
  else filtros.value.textos[columna] = '';
}

function quitarFiltros() {
  filtros.value = filtrosVacios();
  orden.value = { columna: null, desc: false };
}

// Opciones de cada fila (botón a la izquierda)
// Historial de compras / ventas del producto (diálogo con pestañas)
const historialAbierto = ref(false);
const historialDe = ref<Producto | null>(null);
const historialTab = ref<'compras' | 'ventas'>('compras');
function verHistorial(p: Producto, tab: 'compras' | 'ventas') {
  historialDe.value = p;
  historialTab.value = tab;
  historialAbierto.value = true;
}

function accionesDe(p: Producto): Accion[] {
  if (verEliminados.value) {
    return auth.can('Eliminar Productos')
      ? [{ label: 'Restaurar', icon: 'restore', color: 'positive', fn: () => restaurar(p) }]
      : [];
  }
  const acciones: Accion[] = [
    { label: 'Stock por compra', icon: 'inventory', fn: () => verLotes(p) },
  ];
  // Abre una compra nueva con este producto ya agregado
  if (auth.can('Crear Compras'))
    acciones.push({
      label: 'Agregar compra',
      icon: 'add_shopping_cart',
      color: 'primary',
      fn: () =>
        void router.push({
          path: '/compras/nueva',
          query: { ...sucursal.query.value, producto: p.id },
        }),
    });
  // Historial: cuándo se compró y cuándo se vendió (cada pestaña según su permiso)
  if (auth.can('Ver Compras'))
    acciones.push({
      label: 'Historial de compras',
      icon: 'shopping_cart',
      color: 'primary',
      fn: () => verHistorial(p, 'compras'),
    });
  if (auth.can('Ver Ventas'))
    acciones.push({
      label: 'Historial de ventas',
      icon: 'point_of_sale',
      color: 'positive',
      fn: () => verHistorial(p, 'ventas'),
    });
  if (puedeEditar.value) acciones.push({ label: 'Editar', icon: 'edit', fn: () => abrirEditar(p) });
  if (auth.can('Eliminar Productos'))
    acciones.push({ label: 'Eliminar', icon: 'delete', color: 'negative', fn: () => eliminar(p) });
  return acciones;
}

const columnasLotes: QTableColumn<DetalleCompra>[] = [
  {
    name: 'compra',
    label: 'Compra',
    field: 'compra_id',
    format: (v: number) => `#${v}`,
    align: 'left',
  },
  { name: 'lote', label: 'Lote', field: 'lote', align: 'left' },
  {
    name: 'vence',
    label: 'Vence',
    field: 'fecha_vencimiento',
    format: (v: string | null) => fecha(v),
    align: 'left',
  },
  { name: 'cantidad', label: 'Comprado', field: 'cantidad', align: 'right' },
  { name: 'vendido', label: 'Vendido', field: 'cantidad_vendida', align: 'right' },
  {
    name: 'stock',
    label: 'Stock',
    field: (r) => r.cantidad - r.cantidad_vendida,
    align: 'right',
    classes: 'text-weight-bold',
  },
  {
    name: 'precio',
    label: 'P. compra',
    field: 'precio_compra',
    format: (v: number) => bs(v),
    align: 'right',
  },
];

const ganancia = (p: Producto) => gananciaDe(p.precio_compra, p.precio_venta);
const textoPorcentaje = (p: Producto) => porcentajeDe(p.precio_compra, p.precio_venta);
const colorGanancia = (p: Producto) =>
  ganancia(p) > 0 ? 'text-positive' : ganancia(p) < 0 ? 'text-negative' : 'text-grey-6';

const gananciaForm = computed(() =>
  gananciaDe(Number(form.value.precio_compra) || 0, Number(form.value.precio_venta) || 0),
);
const porcentajeForm = computed(() =>
  porcentajeDe(Number(form.value.precio_compra) || 0, Number(form.value.precio_venta) || 0),
);

function formularioVacio(): Formulario {
  return {
    id: null,
    codigo: '',
    nombre: '',
    nombre_comun: '',
    composicion: '',
    marca: '',
    distribuidora: '',
    unidad: 'UNIDAD',
    registro_sanitario: '',
    pais_origen: '',
    descripcion: '',
    precio_compra: 0,
    precio_venta: 0,
    activo: true,
    imagen: null,
  };
}

function avisar(tipo: 'positive' | 'negative', message: string) {
  $q.notify({ type: tipo, message, position: 'top', timeout: 1500 });
}

function confirmar(titulo: string, mensaje: string, ok: string, color: string) {
  return $q.dialog({
    title: titulo,
    message: mensaje,
    html: true,
    cancel: { label: 'Cancelar', flat: true, color: 'grey-7' },
    ok: { label: ok, color, unelevated: true },
  });
}

// ── Carga (paginada en el servidor: son miles de productos) ──
async function cargar() {
  cargando.value = true;
  try {
    const { data } = await api.get<Paginado<Producto>>('/productos', {
      params: {
        buscar: buscar.value ?? '',
        pagina: paginacion.value.page,
        por_pagina: paginacion.value.rowsPerPage,
        eliminados: verEliminados.value,
        activos: !verEliminados.value && soloActivos.value,
        con_stock: !verEliminados.value && conStock.value,
        ...parametrosFiltro(),
        ...sucursal.params.value,
      },
    });
    productos.value = data.data;
    paginacion.value.rowsNumber = data.total;
  } catch (error) {
    avisar('negative', mensajeError(error));
  } finally {
    cargando.value = false;
  }
}

const alPedir: QTableProps['onRequest'] = ({ pagination }) => {
  paginacion.value.page = pagination.page;
  paginacion.value.rowsPerPage = pagination.rowsPerPage;
  void cargar();
};

function recargar() {
  paginacion.value.page = 1;
  void cargar();
}

watch([buscar, soloActivos, conStock, verEliminados, sucursal.id], recargar);
watch([filtros, orden], recargar, { deep: true });

// ── Cambio rápido de precio desde la tabla ──
// ── Arrastrar y soltar una imagen sobre la fila para cambiar la foto ──
const arrastrandoSobre = ref<number | null>(null);

// Clic en la foto -> verla en grande (si no tiene foto, no hace nada)
const fotoAbierta = ref(false);
const fotoDe = ref<Producto | null>(null);
function verFoto(p: Producto) {
  if (!p.imagen) return;
  fotoDe.value = p;
  fotoAbierta.value = true;
}
const subiendo = reactive(new Set<number>());

function alArrastrar(e: DragEvent, p: Producto) {
  if (!puedeEditar.value || !arrastraImagen(e)) return;
  e.preventDefault(); // permite soltar
  if (e.dataTransfer) e.dataTransfer.dropEffect = 'copy';
  arrastrandoSobre.value = p.id;
}

function alSalir(e: DragEvent, p: Producto) {
  // Ignora el paso por los elementos de adentro de la celda
  const celda = e.currentTarget as HTMLElement;
  if (e.relatedTarget instanceof Node && celda.contains(e.relatedTarget)) return;
  if (arrastrandoSobre.value === p.id) arrastrandoSobre.value = null;
}

async function alSoltar(e: DragEvent, p: Producto) {
  if (!puedeEditar.value) return;
  e.preventDefault();
  arrastrandoSobre.value = null;
  if (subiendo.has(p.id)) return;
  subiendo.add(p.id);
  try {
    p.imagen = await subirFotoProducto(p.id, await imagenSoltada(e));
    avisar('positive', `Foto actualizada: ${p.nombre}`);
  } catch (error) {
    avisar('negative', errorFoto(error));
  } finally {
    subiendo.delete(p.id);
  }
}

async function guardarPrecio(p: Producto, campo: 'precio_compra' | 'precio_venta', valor: number) {
  const nuevo = Number(valor);
  if (!Number.isFinite(nuevo) || nuevo < 0) return avisar('negative', 'Precio inválido');
  if (nuevo === p[campo]) return;
  const antes = p[campo];
  p[campo] = nuevo;
  try {
    const { data } = await api.put<{ precio_compra: number; precio_venta: number }>(
      `/productos/${p.id}/precios`,
      { precio_compra: p.precio_compra, precio_venta: p.precio_venta },
    );
    p.precio_compra = data.precio_compra;
    p.precio_venta = data.precio_venta;
    avisar('positive', 'Precio actualizado');
  } catch (error) {
    p[campo] = antes;
    avisar('negative', mensajeError(error, 'No se pudo cambiar el precio'));
  }
}

// ── Diálogo ─────────────────────────────────────────────
function limpiarFoto() {
  if (fotoPreview.value) URL.revokeObjectURL(fotoPreview.value);
  fotoArchivo.value = null;
  fotoPreview.value = null;
  quitarFoto.value = false;
  if (inputFoto.value) inputFoto.value.value = '';
}

async function cargarUnidades() {
  if (unidades.value.length) return;
  unidades.value = (await api.get<string[]>('/productos/unidades')).data;
}

function abrirNuevo() {
  limpiarFoto();
  form.value = formularioVacio();
  dialogo.value = true;
  void cargarUnidades();
}

function abrirEditar(p: Producto) {
  limpiarFoto();
  form.value = {
    id: p.id,
    codigo: p.codigo ?? '',
    nombre: p.nombre,
    nombre_comun: p.nombre_comun ?? '',
    composicion: p.composicion ?? '',
    marca: p.marca ?? '',
    distribuidora: p.distribuidora ?? '',
    unidad: p.unidad,
    registro_sanitario: p.registro_sanitario ?? '',
    pais_origen: p.pais_origen ?? '',
    descripcion: p.descripcion ?? '',
    precio_compra: p.precio_compra,
    precio_venta: p.precio_venta,
    activo: p.activo,
    imagen: p.imagen,
  };
  dialogo.value = true;
  void cargarUnidades();
}

function elegirFoto(e: Event) {
  const archivo = (e.target as HTMLInputElement).files?.[0];
  if (!archivo) return;
  if (!archivo.type.startsWith('image/')) return avisar('negative', 'Elige una imagen');
  if (archivo.size > 10 * 1024 * 1024)
    return avisar('negative', 'La imagen no debe pasar de 10 MB');
  usarFoto(archivo);
}

function usarFoto(archivo: File) {
  limpiarFoto();
  fotoArchivo.value = archivo;
  fotoPreview.value = URL.createObjectURL(archivo);
}

// Soltar una imagen sobre la foto del formulario (se sube al guardar)
const soltandoEnForm = ref(false);
async function soltarEnForm(e: DragEvent) {
  soltandoEnForm.value = false;
  try {
    usarFoto(await imagenSoltada(e));
  } catch (error) {
    avisar('negative', errorFoto(error));
  }
}

function borrarFoto() {
  const habiaGuardada = !!form.value.imagen;
  limpiarFoto();
  quitarFoto.value = habiaGuardada;
}

async function guardar() {
  guardando.value = true;
  const f = form.value;
  try {
    const datos = {
      codigo: f.codigo,
      nombre: f.nombre,
      nombre_comun: f.nombre_comun,
      composicion: f.composicion,
      marca: f.marca,
      distribuidora: f.distribuidora,
      unidad: f.unidad,
      registro_sanitario: f.registro_sanitario,
      pais_origen: f.pais_origen,
      descripcion: f.descripcion,
      precio_compra: Number(f.precio_compra) || 0,
      precio_venta: Number(f.precio_venta) || 0,
      activo: f.activo,
    };
    let id = f.id;
    if (id) {
      await api.put(`/productos/${id}`, datos);
    } else {
      id = (await api.post<{ id: number }>('/productos', datos)).data.id;
    }

    if (fotoArchivo.value) {
      const fd = new FormData();
      fd.append('imagen', fotoArchivo.value);
      await api.post(`/productos/${id}/imagen`, fd);
    } else if (quitarFoto.value) {
      await api.delete(`/productos/${id}/imagen`);
    }

    dialogo.value = false;
    avisar('positive', f.id ? 'Producto actualizado' : 'Producto creado');
    await cargar();
  } catch (error) {
    avisar('negative', mensajeError(error, 'Error al guardar'));
  } finally {
    guardando.value = false;
  }
}

// ── Acciones ────────────────────────────────────────────
async function verLotes(p: Producto) {
  lotesDe.value = p;
  lotes.value = [];
  dialogoLotes.value = true;
  cargandoLotes.value = true;
  try {
    const { data } = await api.get<{ producto: Producto; lotes: DetalleCompra[] }>(
      `/productos/${p.id}`,
      { params: sucursal.params.value },
    );
    lotesDe.value = data.producto;
    lotes.value = data.lotes;
  } catch (error) {
    avisar('negative', mensajeError(error));
  } finally {
    cargandoLotes.value = false;
  }
}

function eliminar(p: Producto) {
  confirmar(
    'Eliminar producto',
    `¿Eliminar <b>${p.nombre}</b>? Podrás restaurarlo desde "Eliminados".`,
    'Eliminar',
    'negative',
  ).onOk(() => {
    api
      .delete(`/productos/${p.id}`)
      .then(() => {
        avisar('positive', 'Producto eliminado');
        return cargar();
      })
      .catch((error) => avisar('negative', mensajeError(error)));
  });
}

function restaurar(p: Producto) {
  confirmar('Restaurar producto', `¿Restaurar <b>${p.nombre}</b>?`, 'Restaurar', 'positive').onOk(
    () => {
      api
        .put(`/productos/${p.id}/restore`)
        .then(() => {
          avisar('positive', 'Producto restaurado');
          return cargar();
        })
        .catch((error) => avisar('negative', mensajeError(error)));
    },
  );
}

onMounted(() => {
  void cargar();
  void cargarUnidades(); // opciones del filtro de la columna Unidad
});
</script>

<style scoped>
.buscador {
  width: 280px;
}
.buscador :deep(.q-field__control),
.buscador :deep(.q-field__marginal) {
  height: 32px;
  min-height: 32px;
}
.tabla {
  border-radius: 8px;
  border-color: var(--rosa-100);
}
/* Alto fijo: la tabla se desplaza por dentro, así la barra horizontal
   y la paginación quedan siempre a la vista (sin bajar toda la página) */
.tabla-fija {
  max-height: calc(100vh - 54px - 66px);
}
.tabla-fija :deep(.q-table__middle) {
  flex: 1 1 auto;
}
.tabla-fija :deep(thead tr th) {
  position: sticky;
  top: 0;
  z-index: 2;
}
.tabla-fija :deep(thead tr th.col-producto) {
  z-index: 3;
}
.tabla :deep(.tabla-header) th {
  background: var(--rosa-50);
  color: #7d3150;
  font-size: 11px;
  font-weight: 700;
  text-transform: uppercase;
  padding: 4px 8px;
}
.tabla :deep(tbody td) {
  padding: 2px 8px;
  height: 30px;
  font-size: 12.5px;
  white-space: nowrap;
}
/* Líneas de celda suaves, como una hoja de cálculo */
.tabla :deep(td),
.tabla :deep(th) {
  border-color: #f1dde6 !important;
}
.tabla :deep(tbody tr:nth-child(even)) {
  background: #fdf7fa;
}
.th-filtro {
  white-space: nowrap;
}
.celda-producto {
  max-width: 280px;
}
/* Celda resaltada mientras se arrastra una imagen encima */
.tabla :deep(td.celda-producto--soltar) {
  background: #fce4ec !important;
  outline: 2px dashed var(--q-primary);
  outline-offset: -2px;
}
.foto-grande {
  width: min(92vw, 640px);
  max-width: 92vw;
}
.foto-grande__img {
  display: flex;
  align-items: center;
  justify-content: center;
  background: #fff;
  padding: 8px;
}
.foto-grande__img img {
  max-width: 100%;
  max-height: 75vh;
  object-fit: contain;
}
.foto-celda {
  position: relative;
  flex: none;
}
.foto-celda__cargando {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(255, 255, 255, 0.75);
  border-radius: 8px;
}
/* Textos largos (genérico, marca, distribuidora…): se cortan con "…" para que entren más columnas */
.tabla :deep(td.corta) {
  max-width: 150px;
  overflow: hidden;
  text-overflow: ellipsis;
}
/* El producto queda fijo al desplazar la tabla hacia los costados */
.tabla :deep(td.celda-producto),
.tabla :deep(th.col-producto) {
  position: sticky;
  left: 0;
  z-index: 1;
  background: #fff;
}
.tabla :deep(tbody tr:nth-child(even) td.celda-producto) {
  background: #fdf7fa;
}
.tabla :deep(th.col-producto) {
  z-index: 2;
  background: var(--rosa-50);
}
.nombre {
  font-weight: 600;
  line-height: 1.2;
}
.editable {
  cursor: pointer;
  text-decoration: underline dotted #c9a3b4;
  text-underline-offset: 3px;
}
.porcentaje {
  font-weight: 700;
  font-size: 11.5px;
}
.stock {
  display: inline-block;
  min-width: 34px;
  padding: 1px 6px;
  border-radius: 99px;
  font-weight: 700;
  font-size: 12px;
}
.stock--si {
  background: #e8f5e9;
  color: #2e7d32;
}
.stock--no {
  background: #eeeeee;
  color: #9e9e9e;
}
.dialogo-card {
  width: min(96vw, 680px);
  max-width: 680px;
}
.dialogo-body {
  overflow-y: auto;
  max-height: calc(90vh - 40px);
}
.precios {
  background: var(--rosa-50);
  border-radius: 8px;
  padding: 4px 6px 6px;
}
.resumen-lotes {
  background: var(--rosa-50);
  border-radius: 8px;
  padding: 4px;
}
.foto {
  position: relative;
  border-radius: 10px;
  cursor: pointer;
  overflow: hidden;
}
.foto__overlay {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(125, 49, 80, 0.45);
  opacity: 0;
  transition: opacity 0.18s;
}
.foto--soltar {
  outline: 2px dashed var(--q-primary);
  outline-offset: 2px;
}
.foto--soltar .foto__overlay {
  opacity: 1;
}
.foto:hover .foto__overlay {
  opacity: 1;
}
@media (max-width: 599px) {
  .buscador {
    width: 100%;
  }
  .dialogo-card {
    width: 100%;
    max-width: none;
  }
}
</style>
