<template>
  <!-- Botón "Opciones" de cada fila (va en la primera columna, a la izquierda) -->
  <q-btn-dropdown
    v-if="acciones.length"
    label="Opciones"
    no-caps
    dense
    unelevated
    size="11px"
    color="primary"
    class="btn-opciones"
  >
    <q-list dense style="min-width: 190px">
      <q-item
        v-for="accion in acciones"
        :key="accion.label"
        clickable
        v-close-popup
        @click="accion.fn()"
      >
        <q-item-section avatar class="btn-opciones__icono">
          <q-icon :name="accion.icon" :color="accion.color ?? 'grey-8'" size="18px" />
        </q-item-section>
        <q-item-section :class="accion.color === 'negative' ? 'text-negative' : ''">
          {{ accion.label }}
        </q-item-section>
      </q-item>
    </q-list>
  </q-btn-dropdown>
</template>

<script setup lang="ts">
export interface Accion {
  label: string;
  icon: string;
  color?: string;
  fn: () => void;
}

defineProps<{ acciones: Accion[] }>();
</script>

<style scoped>
.btn-opciones {
  border-radius: 6px;
  padding: 0 4px 0 8px;
}
.btn-opciones__icono {
  min-width: 30px;
}
</style>
