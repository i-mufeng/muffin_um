# muffin_um - 批量解密加密音频文件工具

`muffin_um` 是一个用 Rust 编写的批量解密加密音频文件工具，支持多种主流音乐平台的加密格式。

## 功能特性

- 🔄 **递归遍历目录**：自动检测和解密加密音频文件
- 📁 **保留目录结构**：支持指定目标目录，保留原目录结构
- 🎵 **歌词文件处理**：可选择是否保留歌词文件（.lrc文件）
- 📊 **详细进度显示**：美观的进度条和详细的错误信息输出
- 🎯 **智能格式检测**：自动检测解密后的音频格式，如 mflac 解密后为 flac 而非 mp3

## 支持的格式

| 平台 | 加密格式 | 解密后格式 | 说明 |
|------|----------|------------|------|
| 网易云音乐 | `.ncm` | `mp3/flac/m4a` | 自动检测音频类型 |
| 酷狗音乐 | `.kgm` | `mp3/flac/m4a` | 支持 v2/v3/v5 版本 |
| QQ音乐 | `.qmcflac` | `flac` | QMCv1 格式 |
| QQ音乐 | `.mflac/.mgg` | 自动检测 | QMCv2 格式；文件内无 ekey 时使用兼容 key，仍会做音频检测 |
| 蜻蜓FM | `.xm` | 自动检测 | 需要 `--qtfm-device-key` 或 `--qtfm-device` |
| 喜马拉雅 | `.x2m/.x3m` | 自动检测 | Android 格式 |
| 喜马拉雅 | `.xm` | 自动检测 | PC 格式，需 `--xm-format xmly-pc` |
| JOOX音乐 | `.joox` | 自动检测 | 需要 `--joox-device-guid` |

## 安装

### 从源码编译

```bash
# 克隆仓库
git clone <repository-url>
cd lib_um_crypto_rust

# 编译 muffin_um
cd muffin_um
cargo build --release

# 可执行文件位于 target/release/muffin_um
```

## 使用方法

### 基本用法

```bash
# 解密当前目录下的所有加密文件
muffin_um

# 解密指定目录下的所有加密文件
muffin_um /path/to/music/files

# 指定输出目录
muffin_um /path/to/source -o /path/to/output

# 显示详细信息
muffin_um -v

# 不保留歌词文件
muffin_um --no-keep-lyrics
```

### 命令行参数

| 参数 | 短参数 | 默认值 | 说明 |
|------|--------|--------|------|
| `source_dir` | - | 当前目录 | 源目录路径（可选） |
| `--output-dir` | `-o` | 当前目录 | 目标目录路径 |
| `--no-keep-lyrics` | - | `false` | 不复制歌词文件 |
| `--verbose` | `-v` | `false` | 显示详细信息 |
| `--buffer-size` | `-B` | `4MB` | 缓冲区大小 |
| `--qmc-ekey` | - | - | QMCv2 外部 ekey，支持原始 ekey 或 `decrypted:<base64_raw_key>` |
| `--on-conflict` | - | `skip` | 输出冲突策略：`skip`、`overwrite`、`rename` |
| `--allow-output-in-source` | - | `false` | 允许输出目录等于或位于源目录内 |
| `--qtfm-device-key` | - | - | 蜻蜓 FM 设备 key，16 字节 hex |
| `--qtfm-device` | - | - | 蜻蜓 FM 设备信息 CSV |
| `--joox-device-guid` | - | - | JOOX 设备 GUID |
| `--xm-format` | - | `qtfm` | `.xm` 解析为 `qtfm` 或 `xmly-pc` |

### 示例

```bash
# 解密音乐文件夹，输出到解密文件夹，显示详细信息
muffin_um /Users/music/encrypted -o /Users/music/decrypted -v

# 使用自定义缓冲区大小（8MB）
muffin_um /path/to/files -B 8388608

# 不保留歌词文件
muffin_um /path/to/files --no-keep-lyrics

# 目标文件已存在时自动改名
muffin_um /path/to/files -o /path/to/output --on-conflict rename

# 目标文件已存在时覆盖
muffin_um /path/to/files -o /path/to/output --on-conflict overwrite

# 输出到源目录内部
muffin_um /path/to/files -o /path/to/files/out --allow-output-in-source

# 使用外部 QMCv2 ekey
muffin_um /path/to/files --qmc-ekey "your-ekey"

# 使用已解密的 QMCv2 raw key
muffin_um /path/to/files --qmc-ekey "decrypted:base64-raw-key"

# 解密蜻蜓 FM .xm 文件
muffin_um /path/to/files --xm-format qtfm --qtfm-device-key 00112233445566778899aabbccddeeff

# 将 .xm 按喜马拉雅 PC 格式处理
muffin_um /path/to/files --xm-format xmly-pc

# 解密 JOOX 文件
muffin_um /path/to/files --joox-device-guid your-device-guid
```

## 输出示例

### 详细模式输出

```
[2024-01-01T12:00:00Z INFO] 开始处理目录: /path/to/music
[2024-01-01T12:00:00Z INFO] 输出目录: /path/to/output
[2024-01-01T12:00:00Z INFO] 保留歌词文件: true
[2024-01-01T12:00:00Z INFO] 缓冲区大小: 4 MB
[2024-01-01T12:00:00Z INFO] 找到 5 个文件需要处理

[00:00:01] ██████████████████████████████████████ 5/5 处理: song1.ncm
[2024-01-01T12:00:01Z INFO] ✅ 成功处理: /path/to/music/song1.ncm
[2024-01-01T12:00:01Z INFO] ✅ 成功处理: /path/to/music/song2.kgm
[2024-01-01T12:00:02Z INFO] ✅ 成功处理: /path/to/music/song3.qmcflac
[2024-01-01T12:00:02Z INFO] ❌ 处理失败 /path/to/music/song4.ncm: 不支持的文件类型
[2024-01-01T12:00:03Z INFO] ✅ 成功处理: /path/to/music/song5.mflac

[2024-01-01T12:00:03Z INFO] 处理完成统计:
[2024-01-01T12:00:03Z INFO]   成功: 4 个文件
[2024-01-01T12:00:03Z INFO]   失败: 1 个文件
[2024-01-01T12:00:03Z INFO]   总计: 5 个文件
[2024-01-01T12:00:03Z INFO]   成功率: 80.0%
[2024-01-01T12:00:03Z INFO] 处理完成，耗时: 3.2s
```

### 静默模式输出

```
找到 5 个文件需要处理
处理完成统计:
  成功: 4 个文件
  失败: 1 个文件
  总计: 5 个文件
  成功率: 80.0%
```

## 注意事项

1. **文件权限**：确保对源目录和目标目录有读写权限
2. **磁盘空间**：确保目标目录有足够的磁盘空间
3. **文件覆盖**：如果目标文件已存在，默认跳过且不覆盖；可用 `--on-conflict overwrite` 覆盖或 `--on-conflict rename` 自动改名
4. **输出目录**：默认禁止输出目录等于或位于源目录内，避免污染源目录；确认需要时使用 `--allow-output-in-source`
5. **QMCv2 ekey**：`.mflac/.mgg` 会优先使用文件内 ekey；缺失时可用 `--qmc-ekey` 指定，仍缺失则使用兼容 key 并做音频检测
6. **歌词文件**：只有同名的 `.lrc` 文件才会被复制，复制失败不会影响音频成功统计
7. **格式检测**：工具会自动检测解密后的音频格式，无法识别时会报错，避免生成假成功文件
8. **私有参数**：QTFM/JOOX 需要真实设备参数；缺少参数时会失败，不会使用默认假密钥
9. **`.xm` 歧义**：默认按 QTFM 处理，如需喜马拉雅 PC 格式请指定 `--xm-format xmly-pc`

## 技术实现

- **语言**：Rust
- **音频检测**：使用 `um_audio` 库进行音频格式检测
- **进度显示**：使用 `indicatif` 库提供美观的进度条
- **日志系统**：使用 `log` 和 `env_logger` 进行日志输出
- **文件遍历**：使用 `walkdir` 库进行递归文件遍历

## 许可证

本项目采用 MIT 许可证。详见 [LICENSE](../LICENSE_MIT) 文件。

## 贡献

欢迎提交 Issue 和 Pull Request！

## 相关项目

- [um_cli](../um_cli/) - 单文件解密工具
- [um_wasm](../um_wasm/) - WebAssembly 版本
- [um_crypto](../um_crypto/) - 核心解密库
