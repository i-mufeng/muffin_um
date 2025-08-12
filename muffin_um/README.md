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
| QQ音乐 | `.mflac/.mgg` | `flac` | QMCv2 格式 |
| 蜻蜓FM | `.xm` | `m4a` | 需要设备信息 |
| 喜马拉雅 | `.x2m/.x3m` | `m4a` | Android 格式 |
| JOOX音乐 | `.joox` | `mp3` | 需要设备GUID |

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
| `--keep-lyrics` | `-k` | `true` | 是否保留歌词文件 |
| `--verbose` | `-v` | `false` | 显示详细信息 |
| `--buffer-size` | `-B` | `4MB` | 缓冲区大小 |

### 示例

```bash
# 解密音乐文件夹，输出到解密文件夹，显示详细信息
muffin_um /Users/music/encrypted -o /Users/music/decrypted -v

# 使用自定义缓冲区大小（8MB）
muffin_um /path/to/files -B 8388608

# 不保留歌词文件
muffin_um /path/to/files --no-keep-lyrics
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
3. **文件覆盖**：如果目标文件已存在，会被覆盖
4. **歌词文件**：只有同名的 `.lrc` 文件才会被复制
5. **格式检测**：工具会自动检测解密后的音频格式，确保使用正确的文件扩展名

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
