<script setup lang="ts">
// Lacus brand mark: the stencil wordmark, the global `.brand-mark` (styles/shell.css), sized with
// font-size. `animated`: a cut like the logo's runs through the letters, the startup loading
// indicator. index.html masks with the same SVG before the bundle loads; keep them in step.
withDefaults(defineProps<{ animated?: boolean }>(), { animated: false })
</script>

<template>
  <span class="brand-mark" :class="{ 'is-animated': animated }" />
</template>

<style scoped>
.brand-mark.is-animated {
  background-image: linear-gradient(var(--stencil-angle), transparent 47%, var(--background) 47% 53%, transparent 53%);
  background-repeat: no-repeat;
  background-size: 100% 300%;
  animation: brand-mark-cut 1.6s var(--ease-out) infinite;
}
@keyframes brand-mark-cut {
  from { background-position: 0 100%; }
  to { background-position: 0 0; }
}
@media (prefers-reduced-motion: reduce) {
  .brand-mark.is-animated { background-image: none; animation: none; }
}
</style>
