<template>
  <q-page class="q-pa-md">
    <q-card flat bordered class="bienvenida">
      <q-card-section class="row items-center q-col-gutter-md">
        <div class="col-auto">
          <img src="/logo.jpg" alt="" class="bienvenida__logo" />
        </div>
        <div class="col">
          <div class="text-h6 text-weight-bold">Hola, {{ auth.user?.nombre }}</div>
          <div class="text-body2 text-grey-7">Bienvenido al sistema de Farmacia DúoFarma.</div>
        </div>
      </q-card-section>
    </q-card>
  </q-page>
</template>

<script setup lang="ts">
import { useAuthStore } from '@/stores/auth';

const auth = useAuthStore();
</script>

<style scoped>
.bienvenida {
  border-radius: 14px;
  border-color: var(--rosa-100);
}
.bienvenida__logo {
  width: 64px;
  height: 64px;
  border-radius: 50%;
  object-fit: cover;
}
</style>
