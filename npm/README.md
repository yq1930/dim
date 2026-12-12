# Lacus 插件类型声明

私有包 `lacus` 为 TypeScript 插件提供类型声明。插件从 `lacus/plugin` 导入所需的类型，运行时由 Lacus 提供对应服务。

```ts
import type { PluginFiles, Settings, Sessions } from 'lacus/plugin'
```

参见 [TypeScript 插件编写指南](../docs/typescript-plugin-authoring.md)。

本包派生自 arcships 的 MIT 源码，版权和许可信息见 [LICENSE](../LICENSE) 和 [NOTICE](../NOTICE)。
