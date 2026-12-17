<script setup lang="ts">
import ShellModal from './ShellModal.vue';

defineProps<{
  open: boolean;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
}>();

const rows = [
  { size: 'XS', chest: '46 cm', length: '65 cm' },
  { size: 'S', chest: '48 cm', length: '67 cm' },
  { size: 'M', chest: '51 cm', length: '69 cm' },
  { size: 'L', chest: '54 cm', length: '72 cm' },
  { size: 'XL', chest: '57 cm', length: '74 cm' },
  { size: 'XXL', chest: '60 cm', length: '76 cm' },
];
</script>

<template>
  <ShellModal :open="open" title="Panduan ukuran jersey" variant="sheet" @close="emit('close')">
    <div class="guide-wrap">
      <p class="guide-note">Toleransi jahit 1 sampai 2 cm. Pilih satu tingkat lebih longgar bila suka potongan santai.</p>
      <table class="size-table">
        <thead>
          <tr>
            <th>Ukuran</th>
            <th>Lebar dada</th>
            <th>Panjang</th>
          </tr>
        </thead>
        <tbody class="tabular-nums">
          <tr v-for="row in rows" :key="row.size">
            <td><strong>{{ row.size }}</strong></td>
            <td>{{ row.chest }}</td>
            <td>{{ row.length }}</td>
          </tr>
        </tbody>
      </table>
    </div>
  </ShellModal>
</template>

<style scoped>
.guide-wrap {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.guide-note {
  margin: 0;
  font-size: 14px;
  color: var(--muted);
}

.size-table {
  width: 100%;
  border-collapse: collapse;
  background: var(--surface);
  border-radius: 14px;
  overflow: hidden;
}

.size-table th,
.size-table td {
  padding: 12px 14px;
  text-align: left;
  border-bottom: 1px solid var(--border);
  font-size: 14px;
}

.size-table th {
  color: var(--muted);
  font-size: 12px;
  text-transform: uppercase;
}
</style>
