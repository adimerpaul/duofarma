<template>
  <div class="producto-foto" :style="{ width: size, height: size }">
    <img v-if="url && !fallo" :src="url" alt="" loading="lazy" @error="fallo = true" />
    <q-icon v-else name="medication" color="pink-3" :size="`calc(${size} * 0.55)`" />
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { imagenProductoUrl } from '@/utils/productos';

const props = withDefaults(
  defineProps<{
    imagen?: string | null | undefined; // archivo guardado en el back
    preview?: string | null | undefined; // imagen local recién elegida
    size?: string;
  }>(),
  { imagen: null, preview: null, size: '44px' },
);

const fallo = ref(false);
const url = computed(() => props.preview ?? imagenProductoUrl(props.imagen));
watch(url, () => (fallo.value = false));
</script>

<style scoped>
.producto-foto {
  flex: none;
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  border-radius: 10px;
  background: #fff;
  border: 1px solid var(--rosa-100);
}
.producto-foto img {
  width: 100%;
  height: 100%;
  object-fit: contain;
}
</style>
