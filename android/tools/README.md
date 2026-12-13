# 内置 adb（无线调试）

目标：不依赖 Shizuku，App 自己带一份 `adb`，用 Android 11+ 的「无线调试 → 使用配对码配对设备」拿到 shell。

## 结构

```
adb-bin（Termux android-tools 37.0.1 里的 aarch64 二进制）
  └── 依赖 57 个 .so：libprotobuf / fmt / abseil / brotli / lz4 / zstd / zlib / libc++
```

## 两个脚本

| 脚本 | 作用 |
| --- | --- |
| `收拢依赖.py` | 从 `packages.termux.dev` 的 pool 目录逐包抓 deb，递归解析 `DT_NEEDED`，直到依赖闭包无缺口 |
| `重建干净库.py` | 从缓存的 deb 里**原样**提取 .so，只做最小改名，产出可直接塞进 APK 的目录 |

## 关键教训（血泪版）

**1. 不要用 patchelf 改 Android 的 .so。**
它会把文件重构膨胀（实测 `libc++_shared.so` 从 1,423,696 → 1,620,960 字节，动态段整体搬家），链接器随后报错。正确做法是**只原地改写 `.dynstr` 里的 DT_NEEDED 字符串**，ELF 其余字节一个不动。

**2. SONAME 不必等于文件名。**
链接器按**文件名**解析 `DT_NEEDED`，所以只要把各库的 NEEDED 字符串改成短名（`libc++_shared.so` → `libcxx_t.so`），文件名同步改掉即可，不用改 SONAME 字段。

**3. Termux deb 里的 `libz.so.1`、`libzstd.so.1` 是软链接。**
`tarfile.isfile()` 看不见它们，必须跟随 `linkname` 取实际文件。

**4. 包名不是想当然。**
`libabsl` → 实为 `abseil-cpp`，`libfmt` → `fmt`，`libbrotli` → `brotli`，`libzstd` → `zstd`。

**5. `Packages.gz` 别整份下。**
未压缩体积约 783MB，会截断。改用 pool 目录列表逐包抓。

**6. WebView 的 `@JavascriptInterface` 按「方法名 + 参数个数」匹配。**
个数不对就抛 `Method not found`。所以 JS 桥必须按签名传参：0 参数方法传 `[]`，1 参数传 `[a]`，2 参数传 `[a,b]`，用 `apply` 展开。

## 运行时环境变量（AdbRunner.java）

```
HOME            <files>/adbhome
TMPDIR          <cache>/adbtmp
LD_LIBRARY_PATH <nativeLibraryDir>
ANDROID_ADB_SERVER_PORT 5037
ADB_MDNS        0
```

## 用法

1. 设置 → 系统 → 开发者选项 → 无线调试 → 「使用配对码配对设备」，记下 `IP:配对端口` 和六位码（弹窗别关）
2. App 里填这两项 → 点「配对」，等 `Successfully paired`
3. 回「无线调试」主页，抄「IP 地址和端口」里的**端口** → 填连接框 → 点「连接」
4. 点「跑 id」，看到 `uid=2000(shell)` 就成了

配对端口和连接端口**永远不是同一个数字**，这是 Android 的设计。

## 自检

抽屉里的「自检（导出原始输出）」会把 `adb version` 的完整 stdout/stderr 落到可复制的文本框里。排障时先看这个：

- `exit 0` + `Running on Linux ... (aarch64)` = 二进制和依赖都正常
- `library not found` = 库没被 installd 提取
- `cannot locate symbol` = libc++ 版本不匹配
- `not accessible for the namespace` = 需要换加载方式
