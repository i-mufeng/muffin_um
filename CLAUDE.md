# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目概述

这是一个 Rust 工作区项目，实现多种加密音频格式的解密算法，支持网易云音乐 (NCM)、酷狗音乐 (KGM)、QQ音乐 (QMC)、蜻蜓FM (QTFM)、喜马拉雅 (XMLY)、JOOX 等平台。

## 常用命令

### 构建与测试

```bash
# 运行所有测试
cargo test --verbose --all

# 构建特定 crate
cargo build -p um_cli
cargo build -p muffin_um

# 构建 release 版本
cargo build --release -p muffin_um

# 构建 WASM (需要 wasm-pack)
cd um_wasm && wasm-pack build --release --target web
```

### Docker 构建 (推荐用于 WASM/NPM 包)

```bash
bash build.sh
```

## 架构概览

### 工作区结构

```
Cargo.toml              # 工作区配置，成员：um_audio, um_crypto/*, um_wasm, um_cli, muffin_um
├── um_crypto/          # 核心解密算法库（子目录为独立 crate）
│   ├── qmc/            # QQ音乐解密 (v1, v2_map, v2_rc4)
│   ├── ncm/            # 网易云音乐解密
│   ├── kgm/            # 酷狗音乐解密 (v2, v3, v5)
│   ├── kuwo/           # 酷我音乐解密
│   ├── joox/           # JOOX 解密
│   ├── mg3d/           # 咪咕3D解密
│   ├── qtfm/           # 蜻蜓FM解密
│   ├── xmly/           # 喜马拉雅解密
│   ├── xiami/          # 虾米音乐解密
│   ├── qrc/            # QRC 歌词解密
│   └── utils/          # 共享工具 (base64, md5)
├── um_audio/           # 音频格式检测库
├── um_cli/             # 单文件解密 CLI 工具
├── um_wasm/            # WebAssembly 绑定层
├── um_wasm_loader/     # NPM 包打包器
└── muffin_um/          # 批量解密工具
```

### 核心设计模式

1. **Decipher 枚举模式**：每个解密库使用枚举封装不同版本的解密器（如 `kgm::Decipher` 包含 V2/V3/V5）
2. **Header 解析**：所有格式都有头部解析，用于识别文件类型和提取密钥
3. **流式解密**：解密操作接受 `&mut [u8]` 和 offset 参数，支持分块处理
4. **EKey 机制**：QMCv2 和 KGMv5 使用外部密钥 (ekey) 进行解密

### 关键类型

- `QMCv2Cipher`：QQ音乐 v2 解密，根据密钥长度自动选择 Map 或 RC4 算法
- `Decipher` (kgm)：酷狗解密器，支持 v2/v3/v5 版本
- `NetEaseCryptoError`：网易云解密错误类型
- `KugouError`：酷狗解密错误类型

## 开发注意事项

### 测试 fixtures

测试数据位于各 crate 的 `src/__fixtures__/` 或 `src/__fixture__/` 目录，格式为 `.bin` 或 `.txt` 文件。

### 依赖关系

- `um_crypto/*` 互不依赖，各自独立
- `um_cli` 和 `muffin_um` 依赖多个 `um_crypto/*` crate
- `um_wasm` 通过 `um_crypto/*` 的 feature flag 选择性引入算法

### WASM 构建要求

- 需要安装 `wasm-pack`
- Rust 工具链需要 `wasm32-unknown-unknown` target
- NPM 包发布需要配置 `.npmrc` 指向私有 registry

## 许可证

Apache License 2.0 + MIT 双协议
