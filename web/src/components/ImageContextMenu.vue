<script setup lang="ts">
import { ref } from "vue"
import { useI18n } from "vue-i18n"
import { Download, Image as ImageIcon } from "lucide-vue-next"
import RowActionMenu from "./RowActionMenu.vue"
import { useImageActions } from "../image-actions"

/** A right click on a picture: copy it, or save it as a file. */
const { t } = useI18n()
const images = useImageActions()
const menu = ref<InstanceType<typeof RowActionMenu>>()
const target = ref<{ src: string; name: string }>()

/** Opens at the pointer when the click hit a picture; `name` names the file when its address names none. */
function open(event: MouseEvent, name: string): void {
  const image = event.target instanceof Element ? event.target.closest("img") : null
  if (image === null) return
  event.preventDefault()
  target.value = { src: image.currentSrc || image.src, name }
  void menu.value?.open(event)
}

defineExpose({ open })
</script>

<template>
  <RowActionMenu ref="menu" :label="t('image.actions')">
    <template #trigger />
    <template v-if="target">
      <button v-if="images.canCopy" type="button" class="ui-menu-item" @click="images.copy(target.src)"><ImageIcon aria-hidden="true" />{{ t("image.copy") }}</button>
      <button type="button" class="ui-menu-item" @click="images.save(target.src, target.name)"><Download aria-hidden="true" />{{ t("image.save") }}</button>
    </template>
  </RowActionMenu>
</template>
