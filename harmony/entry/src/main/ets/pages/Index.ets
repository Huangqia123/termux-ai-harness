import { webview } from '@kit.ArkWeb';

/// 2.1.5 HarmonyOS NEXT 外壳：先承载内置网页界面，后续通过 NAPI 接入 llama.cpp 进程内推理。
@Entry
@Component
struct Index {
  private controller: webview.WebviewController = new webview.WebviewController();

  build() {
    Column() {
      Web({ src: $rawfile('index.html'), controller: this.controller })
        .javaScriptAccess(true)
        .domStorageAccess(true)
        .fileAccess(true)
        .backgroundColor('#07080c')
        .width('100%')
        .height('100%')
    }
    .width('100%')
    .height('100%')
    .backgroundColor('#07080c')
  }
}