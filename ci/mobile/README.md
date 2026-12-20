# 移动端 CI 模板

这两个文件是 2.0.0 移动端未签名打包的 GitHub Actions 工作流模板：

- `ios-unsigned.yml`：macOS Runner 上调 `ios/scripts/build-unsigned-ipa.sh`，上传未签名 `.ipa` artifact
- `harmonyos-unsigned.yml`：在带 `harmonyos` 标签的 self-hosted Runner 上调 `harmony/scripts/build-unsigned-hap.sh`，上传未签名 `.hap` artifact

当前仓库 OAuth 推送凭据没有 `workflow` scope，无法直接推送到 `.github/workflows/`。可以在 GitHub 网页端手动复制过去，或给推送凭据补上 `workflow` scope 后再移动。