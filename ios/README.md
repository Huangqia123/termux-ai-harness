# Termux AI Harness — iOS / iPadOS 2.1.5

当前为 2.1.5 原生外壳骨架：

- `TermuxAIHarness/App/TermuxAIHarnessApp.swift`：SwiftUI 入口
- `TermuxAIHarness/App/WebShellView.swift`：WKWebView 承载内置 `Resources/www` 网页界面
- `TermuxAIHarness/Assets.xcassets/AppIcon.appiconset`：新品牌图标 1024×1024
- `TermuxAIHarness.xcodeproj`：Xcode 工程，Bundle ID `io.github.huangqia123.termuxaiharness`，支持 iPhone + iPad

## 构建未签名 IPA

只能在 macOS + Xcode 上执行：

```bash
bash ios/scripts/build-unsigned-ipa.sh
```

产物：`ios/dist/TermuxAIHarness-2.1.5-ios-unsigned.ipa`

也可以直接打开 `ios/TermuxAIHarness.xcodeproj`，在 Xcode 中选择自己的 Team 签名后真机运行。

## 安装说明

未签名 IPA 不能直接安装到普通 iOS 设备，需要手动签名：

- AltStore / Sideloadly 使用自己的 Apple ID 自签
- 或 Xcode 打开工程，配置自己的 Team 后安装
- 或使用 TrollStore（取决于系统版本）等工具

## 后续工作

iOS 沙箱不允许启动 `llama-server` 子进程，后续需要将 `llama.cpp` 编译为 xcframework 并接入进程内推理，再通过 Swift ↔ JS bridge 提供给网页界面。