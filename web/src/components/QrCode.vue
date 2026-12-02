<script setup lang="ts">
import { computed } from "vue"
import { renderSVG } from "uqr"

/** A QR code of `value`, drawn in the page: dark on white in either theme, so a phone can scan it. */
const props = defineProps<{ value: string; label: string }>()
const svg = computed(() => renderSVG(props.value, { ecc: "M", border: 2, pixelSize: 8, whiteColor: "#ffffff", blackColor: "#111111" }))
</script>

<template>
  <div class="qr-code" role="img" :aria-label="label" v-html="svg" />
</template>

<style scoped>
.qr-code { width: 184px; max-width: 100%; flex: none; padding: var(--space-2); border: 1px solid var(--border); border-radius: var(--radius-lg); background: #ffffff; }
.qr-code :deep(svg) { display: block; width: 100%; height: auto; }
</style>
