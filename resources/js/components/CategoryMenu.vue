<script setup lang="ts">
import { computed } from 'vue';
import { Link } from '@inertiajs/vue3';
import AppIcon, { type IconName } from './AppIcon.vue';

const props = withDefaults(
  defineProps<{
    selectedCity?: string;
  }>(),
  {
    selectedCity: '',
  },
);

const items = computed<Array<{ label: string; icon: IconName; href: string }>>(() => {
  const cityQuery = props.selectedCity
    ? `&city=${encodeURIComponent(props.selectedCity)}`
    : '';
  const allHref = props.selectedCity
    ? `/jelajah?city=${encodeURIComponent(props.selectedCity)}`
    : '/jelajah';

  return [
    {
      label: '5K',
      icon: 'flag',
      href: `/jelajah?distance=5K${cityQuery}`,
    },
    {
      label: 'Road Run',
      icon: 'road',
      href: `/jelajah?terrain=road${cityQuery}`,
    },
    {
      label: 'Trail',
      icon: 'mountain',
      href: `/jelajah?terrain=trail${cityQuery}`,
    },
    {
      label: 'Semua',
      icon: 'grid',
      href: allHref,
    },
  ];
});
</script>

<template>
  <nav class="cat-menu" aria-label="Pintasan kategori lari">
    <Link v-for="item in items" :key="item.label" :href="item.href" class="cat-item">
      <AppIcon :name="item.icon" :size="24" />
      <span class="cat-label">{{ item.label }}</span>
    </Link>
  </nav>
</template>

<style scoped>
.cat-menu {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 8px;
  padding: 6px var(--gutter) 4px;
}

@media (max-width: 340px) {
  .cat-menu {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.cat-item {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-height: 62px;
  padding: 8px 4px;
  border-radius: 14px;
  text-decoration: none;
  color: var(--ink);
  transition: background-color 140ms ease, color 140ms ease;
}

.cat-item:hover {
  background: rgba(250, 250, 252, 0.06);
  color: var(--ink);
}

.cat-label {
  font-size: 13px;
  font-weight: 600;
  line-height: 18px;
  text-align: center;
  color: var(--muted);
}

.cat-item:hover .cat-label {
  color: var(--ink);
}
</style>
