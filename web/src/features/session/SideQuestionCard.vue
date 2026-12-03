<script setup lang="ts">
import { onBeforeUnmount, onMounted } from "vue"
import { useI18n } from "vue-i18n"
import { LoaderCircle, X } from "lucide-vue-next"
import ChatMarkdown from "../../components/ChatMarkdown.vue"

/**
 * The `/btw` answer above the composer: the question, then its answer. It
 * never enters the transcript; Escape or the close button dismisses it.
 */
const props = defineProps<{ id: number; question: string; answer?: string; error?: string }>()
const emit = defineEmits<{ close: [] }>()
const { t } = useI18n()

// Capture phase: the composer's own Escape stops the run, and this one only dismisses.
function onKeydown(event: KeyboardEvent): void {
  if (event.key !== "Escape" || event.isComposing || document.querySelector("dialog[open]") !== null) return
  event.preventDefault()
  event.stopPropagation()
  emit("close")
}
onMounted(() => window.addEventListener("keydown", onKeydown, true))
onBeforeUnmount(() => window.removeEventListener("keydown", onKeydown, true))
</script>

<template>
  <section class="aside-card" :aria-label="t('aside.title')" aria-live="polite">
    <header class="aside-header">
      <span class="aside-tag">/btw</span>
      <span class="aside-question">{{ props.question }}</span>
      <button type="button" class="ui-icon-button aside-close" data-variant="close" data-size="sm" :aria-label="t('aside.close')" @click="emit('close')">
        <X :size="14" aria-hidden="true" />
      </button>
    </header>
    <div class="aside-body">
      <ChatMarkdown v-if="props.answer !== undefined" :content="props.answer" :final="true" :message-id="`aside-${props.id}`" />
      <p v-else-if="props.error !== undefined" class="aside-error">{{ props.error }}</p>
      <p v-else class="aside-pending"><LoaderCircle :size="14" class="is-spinning" aria-hidden="true" />{{ t("aside.answering") }}</p>
    </div>
  </section>
</template>

<style scoped>
.aside-card { border: 1px solid var(--border); border-radius: var(--radius-lg); background: var(--card); font-size: var(--text-sm); }
.aside-header { display: flex; align-items: center; gap: var(--space-2); padding: var(--space-2) var(--space-2) 0 var(--space-3); }
.aside-tag { flex: none; color: var(--muted-foreground); font-family: var(--font-mono); font-size: var(--text-xs); }
.aside-question { min-width: 0; flex: 1; overflow: hidden; font-weight: var(--weight-medium); text-overflow: ellipsis; white-space: nowrap; }
.aside-close { flex: none; }
.aside-body { max-height: 40vh; padding: var(--space-1) var(--space-3) var(--space-3); overflow-y: auto; }
.aside-pending { display: flex; align-items: center; gap: var(--space-2); margin: 0; color: var(--muted-foreground); }
.aside-error { margin: 0; color: var(--danger); overflow-wrap: anywhere; }
</style>
