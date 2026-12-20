# 移动端 CI 模板

这两个文件是 2.0.0 移动端未签名打包的 GitHub Actions 工作流模板：

- `ios-unsigned.yml`：`macos-26` Runner 调 `ios/scripts/build-unsigned-ipa.sh`，上传未签名 `.ipa` artifact
- `harmonyos-unsigned.yml`：`ubuntu-latest` 下载 HarmonyOS Command Line Tools 6.1.1.280（hvigor + API 24 SDK），调 `harmony/scripts/build-unsigned-hap.sh`，上传未签名 `.hap` artifact

仓库内 `.github/workflows/mobile.yml` 已启用 iOS 构建并成功产出 2.0.0 未签名 `.ipa`。新的 PR/提交如果要改 `.github/workflows/`，需要带 `workflow` scope 的凭据或通过 GitHub 网页端提交。
