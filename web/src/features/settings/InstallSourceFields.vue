<script setup lang="ts">
import { useSettingsText } from "../../i18n/settings-general"
import type { InstallSource } from "./install-source"

/** The fields of an install source, for a settings form: its kind, location, Git ref and installation id. */
defineProps<{ source: InstallSource; pathPlaceholder: string; gitPlaceholder: string; idPlaceholder?: string }>()
const s = useSettingsText()
</script>

<template>
  <div class="ui-segmented" role="radiogroup" :aria-label="s('Source type', '来源类型')">
    <button type="button" role="radio" :aria-checked="source.type === 'path'" @click="source.type = 'path'">{{ s('Local folder', '本地文件夹') }}</button>
    <button type="button" role="radio" :aria-checked="source.type === 'git'" @click="source.type = 'git'">{{ s('Git repository', 'Git 仓库') }}</button>
  </div>
  <label><span>{{ source.type === 'path' ? s('Folder', '文件夹') : s('Repository URL', '仓库地址') }}</span><input v-model="source.location" class="ui-field" data-size="md" required spellcheck="false" :placeholder="source.type === 'path' ? pathPlaceholder : gitPlaceholder" /></label>
  <label v-if="source.type === 'git'"><span>{{ s('Git ref (optional)', 'Git 引用（可选）') }}</span><input v-model="source.ref" class="ui-field" data-size="md" spellcheck="false" placeholder="main" /></label>
  <label><span>{{ s('Installation ID (optional)', '安装 ID（可选）') }}</span><input v-model="source.id" class="ui-field" data-size="md" spellcheck="false" :placeholder="idPlaceholder ?? s('Derived from the source', '由来源推导')" /></label>
</template>
