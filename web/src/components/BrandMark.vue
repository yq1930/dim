<script setup lang="ts">
// Lacus brand mark: the app icon itself (desktop/icon.png, from the design file 04-设计/04-Logo/
// Lacus桌面端/lacus-app-icon-lake-blue.png), so the window shows the picture the Dock does. Drawn
// on the icon's own 24px pixel grid and cropped to its tile. `animated`: the bar under the figure
// blinks like a terminal cursor, the loading indicator. index.html paints the same icon before
// the bundle loads, and as its favicon; keep them in step.
import { useId } from "vue"

withDefaults(defineProps<{ animated?: boolean }>(), { animated: false })
/** The gradient's id, one per instance: an id shared by two icons breaks when the first is hidden. */
const lake = useId()
</script>

<template>
  <svg class="brand-mark" :class="{ 'is-animated': animated }" viewBox="78 78 868 868">
    <defs>
      <linearGradient :id="lake" x2="0" y2="1">
        <stop offset="0" stop-color="#0e94e9" />
        <stop offset="1" stop-color="#0768bf" />
      </linearGradient>
    </defs>
    <rect x="78" y="78" width="868" height="868" rx="190" :fill="`url(#${lake})`" />
    <path fill="#e3f7ff" d="M392 366H656V462H704V510H752V558H800V606H824V654H200V606H224V558H248V510H296V462H344V414H392Z" />
    <path fill="#88dcf9" d="M584 270H704V318H656V366H608V414H488V366H536V318H584Z" />
    <path fill="#093768" d="M392 486h72v72h-72zM584 486h72v72h-72z" />
    <path class="brand-mark-cursor" fill="#88dcf9" d="M536 678H752V726H536Z" />
  </svg>
</template>

<style scoped>
/* Unsized: whoever places it gives it a width and a height. */
.is-animated .brand-mark-cursor { animation: brand-mark-cursor 1.1s step-end infinite; }
@keyframes brand-mark-cursor { 50% { opacity: 0; } }
@media (prefers-reduced-motion: reduce) {
  .is-animated .brand-mark-cursor { animation: none; }
}
</style>
