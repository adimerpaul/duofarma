<template>
  <!-- Crear un producto rápido desde la venta, mostrando los parecidos para no duplicar -->
  <q-dialog
    :model-value="modelValue"
    persistent
    @update:model-value="emit('update:modelValue', $event)"
    @show="alAbrir"
  >
    <q-card class="rapido-card">
      <q-card-section class="row items-center q-py-sm bg-primary text-white">
        <q-icon name="add_box" size="20px" class="q-mr-sm" />
        <span class="text-subtitle1 text-weight-bold">Producto rápido</span>
        <q-space />
        <q-btn icon="close" flat round dense @click="emit('update:modelValue', false)" />
      </q-card-section>

      <q-card-section class="q-pb-sm">
        <q-form ref="formRef" @submit.prevent="guardar">
          <q-input
            v-model="nombre"
            label="Nombre del producto *"
            dense
            outlined
            autofocus
            hint="Ej: PARACETAMOL 500 MG X COMP. - INTI"
            :rules="[(v) => !!v?.trim() || 'Escriba el nombre']"
            @keydown.enter.prevent
          >
            <template #append>
              <q-spinner v-if="buscando" size="18px" color="primary" />
            </template>
          </q-input>

          <!-- Parecidos: ayuda a no crear un producto que ya existe -->
          <div v-if="parecidos.length" class="parecidos q-mt-sm">
            <div class="parecidos__titulo" :class="{ 'text-negative': muyParecido }">
              <q-icon :name="muyParecido ? 'warning' : 'help_outline'" size="16px" />
              {{
                muyParecido
                  ? 'Ya existe un producto muy parecido. ¿Es alguno de estos?'
                  : '¿No será alguno de estos? Tócalo para venderlo.'
              }}
            </div>
            <q-list dense separator>
              <q-item
                v-for="p in parecidos"
                :key="p.id"
                clickable
                class="parecido"
                @click="elegir(p)"
              >
                <q-item-section avatar>
                  <ProductoFoto :imagen="p.imagen" size="30px" />
                </q-item-section>
                <q-item-section>
                  <q-item-label class="text-weight-medium" lines="1">{{ p.nombre }}</q-item-label>
                  <q-item-label caption lines="1">
                    {{ p.unidad }}
                    <template v-if="p.marca"> · {{ p.marca }}</template>
                    · stock {{ p.stock }} · Bs {{ p.precio_venta.toFixed(2) }}
                  </q-item-label>
                </q-item-section>
                <q-item-section side>
                  <q-badge
                    rounded
                    :color="p.parecido >= 85 ? 'negative' : p.parecido >= 70 ? 'warning' : 'grey-5'"
                    :label="`${p.parecido}%`"
                  />
                </q-item-section>
              </q-item>
            </q-list>
          </div>

          <!-- Foto: soltar una imagen aquí o hacer clic para elegirla -->
          <div
            class="foto-zona q-mt-sm"
            :class="{ 'foto-zona--sobre': arrastrando }"
            @click="inputFoto?.click()"
            @dragover.prevent="(e: DragEvent) => (arrastrando = arrastraImagen(e))"
            @dragleave="arrastrando = false"
            @drop.prevent="soltarFoto"
          >
            <ProductoFoto :preview="fotoPreview" size="56px" />
            <div class="col">
              <div class="text-weight-medium">
                {{ foto ? 'Foto lista' : 'Foto del producto (opcional)' }}
              </div>
              <div class="text-caption text-grey-7">
                {{
                  foto
                    ? 'Se subirá al crear el producto. Suelta otra para cambiarla.'
                    : 'Arrastra una imagen aquí (también desde otra página) o haz clic para elegirla.'
                }}
              </div>
            </div>
            <q-btn
              v-if="foto"
              flat
              round
              dense
              size="sm"
              icon="close"
              color="negative"
              @click.stop="quitarFoto"
            >
              <q-tooltip>Quitar foto</q-tooltip>
            </q-btn>
            <input
              ref="inputFoto"
              type="file"
              accept="image/*"
              class="hidden"
              @change="elegirFoto"
            />
          </div>

          <div class="row q-col-gutter-sm q-mt-xs">
            <div class="col-12 col-sm-6">
              <q-select
                v-model="unidad"
                :options="unidades"
                label="Unidad *"
                dense
                outlined
                :rules="[(v) => !!v || 'Elija la unidad']"
              />
            </div>
            <div class="col-12 col-sm-6">
              <q-input
                v-model="codigo"
                label="Código de barras"
                dense
                outlined
                @keydown.enter.prevent
              />
            </div>
            <div class="col-6">
              <q-input
                v-model.number="precioVenta"
                type="number"
                step="0.01"
                min="0"
                label="Precio venta *"
                dense
                outlined
                input-class="text-right text-weight-bold"
                :rules="[(v) => Number(v) > 0 || 'Mayor a 0']"
                @keydown.enter.prevent
              />
            </div>
            <div class="col-6">
              <q-input
                v-model.number="precioCompra"
                type="number"
                step="0.01"
                min="0"
                label="Precio compra"
                dense
                outlined
                input-class="text-right"
                hint="Para calcular la ganancia"
                @keydown.enter.prevent
              />
            </div>
            <div class="col-12 col-sm-6">
              <q-input
                v-model="generico"
                label="Genérico (opcional)"
                dense
                outlined
                @keydown.enter.prevent
              />
            </div>
            <div class="col-12 col-sm-6">
              <q-input
                v-model="marca"
                label="Marca / laboratorio (opcional)"
                dense
                outlined
                @keydown.enter.prevent
              />
            </div>
          </div>

          <div class="row justify-end q-gutter-sm q-mt-md">
            <q-btn
              flat
              no-caps
              color="grey-7"
              label="Cancelar"
              @click="emit('update:modelValue', false)"
            />
            <q-btn
              type="submit"
              unelevated
              no-caps
              color="primary"
              icon="add_shopping_cart"
              :label="muyParecido ? 'Crear igual y agregar' : 'Crear y agregar'"
              :loading="guardando"
            />
          </div>
        </q-form>
      </q-card-section>
    </q-card>
  </q-dialog>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useQuasar } from 'quasar';
import { api, mensajeError } from '@/boot/axios';
import type { Producto } from '@/types/producto';
import ProductoFoto from '@/components/ProductoFoto.vue';
import { arrastraImagen, errorFoto, imagenSoltada, subirFotoProducto } from '@/utils/soltarImagen';

type Parecido = Producto & { parecido: number };

const props = withDefaults(defineProps<{ modelValue: boolean; nombreInicial?: string }>(), {
  nombreInicial: '',
});
const emit = defineEmits<{
  'update:modelValue': [abierto: boolean];
  listo: [producto: Producto]; // creado o elegido de los parecidos
}>();

const $q = useQuasar();

const nombre = ref('');
const unidad = ref<string | null>('UNIDAD');
const codigo = ref('');
const precioVenta = ref<number | null>(null);
const precioCompra = ref<number | null>(null);
const generico = ref('');
const marca = ref('');
const unidades = ref<string[]>([]);
const parecidos = ref<Parecido[]>([]);
const buscando = ref(false);
const guardando = ref(false);

// Foto (se sube después de crear el producto)
const foto = ref<File | null>(null);
const fotoPreview = ref<string | null>(null);
const arrastrando = ref(false);
const inputFoto = ref<HTMLInputElement | null>(null);

function ponerFoto(archivo: File) {
  quitarFoto();
  foto.value = archivo;
  fotoPreview.value = URL.createObjectURL(archivo);
}
function quitarFoto() {
  if (fotoPreview.value) URL.revokeObjectURL(fotoPreview.value);
  foto.value = null;
  fotoPreview.value = null;
  if (inputFoto.value) inputFoto.value.value = '';
}
async function soltarFoto(e: DragEvent) {
  arrastrando.value = false;
  try {
    ponerFoto(await imagenSoltada(e));
  } catch (error) {
    $q.notify({ type: 'negative', message: errorFoto(error), position: 'top' });
  }
}
function elegirFoto(e: Event) {
  const archivo = (e.target as HTMLInputElement).files?.[0];
  if (!archivo) return;
  if (!archivo.type.startsWith('image/')) {
    $q.notify({ type: 'negative', message: 'El archivo no es una imagen', position: 'top' });
    return;
  }
  ponerFoto(archivo);
}

const muyParecido = computed(() => (parecidos.value[0]?.parecido ?? 0) >= 85);

async function alAbrir() {
  nombre.value = (props.nombreInicial ?? '').trim().toUpperCase();
  unidad.value = 'UNIDAD';
  codigo.value = '';
  precioVenta.value = null;
  precioCompra.value = null;
  generico.value = '';
  marca.value = '';
  parecidos.value = [];
  quitarFoto();
  if (!unidades.value.length) {
    unidades.value = (await api.get<string[]>('/productos/unidades')).data;
  }
  void buscarParecidos();
}

// Parecidos mientras se escribe (con pausa para no consultar en cada letra)
let temporizador: ReturnType<typeof setTimeout> | undefined;
let pedido = 0;
watch(nombre, () => {
  clearTimeout(temporizador);
  temporizador = setTimeout(() => void buscarParecidos(), 350);
});

async function buscarParecidos() {
  const texto = nombre.value.trim();
  const n = ++pedido;
  if (texto.length < 3) {
    parecidos.value = [];
    return;
  }
  buscando.value = true;
  try {
    const { data } = await api.get<Parecido[]>('/productos/parecidos', {
      params: { nombre: texto },
    });
    if (n === pedido) parecidos.value = data;
  } catch {
    // Si falla la ayuda, igual se puede crear el producto
    if (n === pedido) parecidos.value = [];
  } finally {
    if (n === pedido) buscando.value = false;
  }
}

function elegir(p: Producto) {
  emit('listo', p);
  emit('update:modelValue', false);
}

async function guardar() {
  guardando.value = true;
  try {
    const { data } = await api.post<{ id: number }>('/productos', {
      codigo: codigo.value.trim() || null,
      nombre: nombre.value.trim(),
      nombre_comun: generico.value.trim() || null,
      composicion: null,
      marca: marca.value.trim() || null,
      distribuidora: null,
      unidad: unidad.value,
      registro_sanitario: null,
      pais_origen: null,
      descripcion: null,
      precio_compra: Number(precioCompra.value) || 0,
      precio_venta: Number(precioVenta.value) || 0,
      activo: true,
    });
    // La foto se sube aparte; si falla, el producto igual queda creado
    if (foto.value) {
      try {
        await subirFotoProducto(data.id, foto.value);
      } catch (error) {
        $q.notify({
          type: 'warning',
          message: `Producto creado, pero la foto no se subió: ${errorFoto(error)}`,
          position: 'top',
        });
      }
    }
    const creado = (await api.get<{ producto: Producto }>(`/productos/${data.id}`)).data.producto;
    $q.notify({ type: 'positive', message: `Producto "${creado.nombre}" creado`, position: 'top' });
    quitarFoto();
    elegir(creado);
  } catch (error) {
    $q.notify({ type: 'negative', message: mensajeError(error), position: 'top' });
  } finally {
    guardando.value = false;
  }
}
</script>

<style scoped>
.foto-zona {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px;
  border: 2px dashed #e3b6c9;
  border-radius: 10px;
  background: #fff;
  cursor: pointer;
  transition:
    background 0.15s,
    border-color 0.15s;
}
.foto-zona:hover,
.foto-zona--sobre {
  border-color: var(--q-primary);
  background: var(--rosa-50);
}
.rapido-card {
  width: min(96vw, 620px);
}
.parecidos {
  border: 1px solid var(--rosa-100);
  border-radius: 8px;
  background: var(--rosa-50);
  padding: 4px;
}
.parecidos__titulo {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 2px 6px 4px;
  font-size: 12px;
  font-weight: 700;
  color: #7d3150;
}
.parecido {
  background: #fff;
  border-radius: 6px;
}
</style>
