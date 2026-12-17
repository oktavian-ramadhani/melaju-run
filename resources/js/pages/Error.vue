<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

defineProps<{
  status: number;
}>();
</script>

<template>
  <div class="error-page">
    <div class="surface-card error-card">
      <div class="error-code tabular-nums">{{ status }}</div>
      <h1 class="error-title" data-page-heading tabindex="-1">
        {{ status === 404 ? 'Halaman tidak ditemukan' : status === 403 ? 'Akses dibatasi' : 'Terjadi kendala' }}
      </h1>
      <p class="error-copy">
        Tautan yang kamu buka tidak tersedia atau aksesnya belum diizinkan.
      </p>
      <Link href="/jelajah" class="btn-primary error-cta">Kembali ke Jelajah</Link>
    </div>
  </div>
</template>

<style scoped>
.error-page {
  max-width: 520px;
  margin: 0 auto;
  padding: 36px var(--gutter);
}

.error-card {
  padding: 26px;
  text-align: center;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.error-code {
  font-family: var(--font-display);
  font-size: 52px;
  font-weight: 800;
  line-height: 1;
  color: var(--accent);
}

.error-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 22px;
  font-weight: 700;
  color: var(--ink);
}

.error-copy {
  margin: 0;
  font-size: 14px;
  line-height: 20px;
  color: var(--muted);
}

.error-cta {
  width: 100%;
  margin-top: 6px;
}
</style>
