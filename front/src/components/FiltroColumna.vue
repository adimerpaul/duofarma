<template>
  <!-- Título de columna con autofiltro tipo Excel: ordenar y filtrar -->
  <div class="filtro-col" :class="{ 'filtro-col--activo': activo, 'filtro-col--derecha': derecha }">
    <span class="filtro-col__titulo" @click="alternarOrden">
      {{ titulo }}
      <q-icon
        v-if="orden"
        :name="orden === 'asc' ? 'arrow_upward' : 'arrow_downward'"
        size="13px"
      />
    </span>
    <q-btn
      flat
      dense
      round
      size="8px"
      class="filtro-col__btn"
      :icon="activo ? 'filter_alt' : 'arrow_drop_down'"
      :color="activo ? 'primary' : 'grey-7'"
      @click.stop
    >
      <q-menu anchor="bottom left" self="top left" class="filtro-col__menu">
        <q-list dense style="min-width: 220px">
          <q-item clickable v-close-popup @click="emit('ordenar', 'asc')">
            <q-item-section avatar><q-icon name="arrow_upward" size="18px" /></q-item-section>
            <q-item-section>{{
              tipo === 'numero' ? 'Menor a mayor' : 'Ordenar A → Z'
            }}</q-item-section>
          </q-item>
          <q-item clickable v-close-popup @click="emit('ordenar', 'desc')">
            <q-item-section avatar><q-icon name="arrow_downward" size="18px" /></q-item-section>
            <q-item-section>{{
              tipo === 'numero' ? 'Mayor a menor' : 'Ordenar Z → A'
            }}</q-item-section>
          </q-item>
          <q-separator />

          <div class="q-pa-sm">
            <!-- Texto: contiene -->
            <q-input
              v-if="tipo === 'texto'"
              :model-value="texto"
              dense
              outlined
              clearable
              autofocus
              debounce="350"
              :label="`${titulo} contiene…`"
              @update:model-value="(v) => emit('update:texto', String(v ?? ''))"
            >
              <template #prepend><q-icon name="search" size="16px" /></template>
            </q-input>

            <!-- Número: mínimo y máximo -->
            <div v-else-if="tipo === 'numero'" class="row q-col-gutter-xs">
              <div class="col-6">
                <q-input
                  :model-value="rango.min"
                  type="number"
                  dense
                  outlined
                  clearable
                  debounce="350"
                  label="Desde"
                  @update:model-value="(v) => cambiarRango('min', v)"
                />
              </div>
              <div class="col-6">
                <q-input
                  :model-value="rango.max"
                  type="number"
                  dense
                  outlined
                  clearable
                  debounce="350"
                  label="Hasta"
                  @update:model-value="(v) => cambiarRango('max', v)"
                />
              </div>
            </div>

            <!-- Lista: casillas -->
            <div v-else-if="tipo === 'lista'" class="filtro-col__lista">
              <q-checkbox
                v-for="op in opciones"
                :key="op"
                :model-value="seleccion.includes(op)"
                :label="op"
                dense
                size="sm"
                class="full-width"
                @update:model-value="alternar(op)"
              />
            </div>
          </div>

          <q-item
            v-if="activo"
            clickable
            v-close-popup
            class="text-negative"
            @click="emit('limpiar')"
          >
            <q-item-section avatar><q-icon name="filter_alt_off" size="18px" /></q-item-section>
            <q-item-section>Quitar filtro</q-item-section>
          </q-item>
        </q-list>
      </q-menu>
    </q-btn>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue';

export interface Rango {
  min: number | null;
  max: number | null;
}

const props = withDefaults(
  defineProps<{
    titulo: string;
    tipo: 'texto' | 'numero' | 'lista';
    texto?: string;
    rango?: Rango | undefined;
    seleccion?: string[];
    opciones?: string[];
    orden?: 'asc' | 'desc' | null;
    derecha?: boolean;
  }>(),
  {
    texto: '',
    rango: () => ({ min: null, max: null }),
    seleccion: () => [],
    opciones: () => [],
    orden: null,
    derecha: false,
  },
);

const emit = defineEmits<{
  'update:texto': [valor: string];
  'update:rango': [valor: Rango];
  'update:seleccion': [valor: string[]];
  ordenar: [direccion: 'asc' | 'desc'];
  limpiar: [];
}>();

const activo = computed(() => {
  if (props.tipo === 'texto') return !!props.texto.trim();
  if (props.tipo === 'numero') return props.rango.min !== null || props.rango.max !== null;
  return props.seleccion.length > 0;
});

// Clic en el título: alterna A→Z / Z→A
function alternarOrden() {
  emit('ordenar', props.orden === 'asc' ? 'desc' : 'asc');
}

function cambiarRango(lado: 'min' | 'max', v: string | number | null) {
  const n = v === null || v === '' ? null : Number(v);
  emit('update:rango', { ...props.rango, [lado]: Number.isFinite(n) ? n : null });
}

function alternar(op: string) {
  const nueva = props.seleccion.includes(op)
    ? props.seleccion.filter((s) => s !== op)
    : [...props.seleccion, op];
  emit('update:seleccion', nueva);
}
</script>

<style scoped>
.filtro-col {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  white-space: nowrap;
}
.filtro-col--derecha {
  flex-direction: row-reverse;
}
.filtro-col__titulo {
  cursor: pointer;
  user-select: none;
}
.filtro-col--activo .filtro-col__titulo {
  color: var(--q-primary);
  text-decoration: underline;
}
.filtro-col__lista {
  max-height: 260px;
  overflow-y: auto;
}
</style>
