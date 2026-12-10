<script setup lang="ts">
/** A titled card of the usage page, its controls beside the title. */
defineProps<{ title: string }>()
</script>

<template>
  <section class="usage-card" :aria-label="title">
    <header class="usage-card-header">
      <h2>{{ title }}</h2>
      <slot name="actions" />
    </header>
    <slot />
  </section>
</template>

<style scoped>
.usage-card { min-width: 0; padding: var(--space-4) var(--space-5) var(--space-5); border: 1px solid var(--border); border-radius: var(--radius-lg); background: var(--card); }
.usage-card-header { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: var(--space-3); margin-bottom: var(--space-4); }
.usage-card-header h2 { margin: 0; font-size: var(--text-md); font-weight: var(--weight-medium); }
</style>
