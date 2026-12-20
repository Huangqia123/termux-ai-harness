# Termux AI Harness — HarmonyOS NEXT 2.0.0

当前为 2.0.0 Stage 模型工程骨架：

- `AppScope/app.json5`：bundleName `io.github.huangqia123.termuxaiharness`，versionName `2.0.0`
- `entry/src/main/ets/entryability/EntryAbility.ets`：UIAbility 入口
- `entry/src/main/ets/pages/Index.ets`：ArkUI Web 组件承载内置网页界面
- `entry/src/main/resources/rawfile/`：内置网页界面、字体与品牌 Logo
- `entry/src/main/module.json5`：phone / tablet 设备类型，申请网络权限

## 构建未签名 HAP

需要安装 DevEco Studio 5.0+（HarmonyOS NEXT / API 12）及其命令行工具，确保 `hvigorw` 可用：

```bash
export HVIGORW=/path/to/hvigorw
bash harmony/scripts/build-unsigned-hap.sh
```

产物：`harmony/dist/TermuxAIHarness-2.0.0-harmonyos-unsigned.hap`

## 手动签名与安装

未签名 HAP 不能直接安装到 HarmonyOS NEXT 真机：

- DevEco Studio 打开 `harmony/`，使用自动签名或手动配置 p12 / cer / p7b 后安装
- 或使用 HarmonyOS SDK 的 `hap-sign-tool` 对未签名 HAP 手动签名

## 后续工作

HarmonyOS NEXT 不能运行 Android APK，也不能直接复用 Termux；后续需要把 `llama.cpp` 编译为 HarmonyOS 原生库并通过 NAPI 暴露给 ArkTS / Web 页面，实现进程内推理。