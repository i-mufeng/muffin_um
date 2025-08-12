# muffin_um 测试示例

## 基本测试

### 1. 帮助信息测试
```bash
muffin_um --help
muffin_um --version
```

### 2. 空目录测试
```bash
# 设置日志级别并运行
$env:RUST_LOG="info"
muffin_um -v
```

### 3. 参数测试
```bash
# 测试不同的参数组合
muffin_um --output-dir ./output -v
muffin_um --no-keep-lyrics -v
muffin_um -B 8388608 -v  # 8MB 缓冲区
```

## 实际文件测试

### 准备测试文件
1. 创建测试目录结构：
```
test_files/
├── ncm/
│   ├── song1.ncm
│   └── song2.ncm
├── kgm/
│   └── song3.kgm
├── qmc/
│   ├── song4.qmcflac
│   └── song5.mflac
└── lyrics/
    ├── song1.lrc
    └── song2.lrc
```

### 运行测试
```bash
# 测试基本功能
muffin_um test_files -o output -v

# 测试不保留歌词
muffin_um test_files -o output --no-keep-lyrics -v

# 测试自定义缓冲区
muffin_um test_files -o output -B 16777216 -v  # 16MB
```

## 预期输出

### 成功处理
```
[INFO] 开始处理目录: test_files
[INFO] 输出目录: output
[INFO] 保留歌词文件: true
[INFO] 缓冲区大小: 4 MB
[INFO] 找到 5 个文件需要处理

[进度条] ██████████████████████████████████████ 5/5
[INFO] ✅ 成功处理: test_files/ncm/song1.ncm
[INFO] ✅ 成功处理: test_files/ncm/song2.ncm
[INFO] ✅ 成功处理: test_files/kgm/song3.kgm
[INFO] ✅ 成功处理: test_files/qmc/song4.qmcflac
[INFO] ✅ 成功处理: test_files/qmc/song5.mflac

[INFO] 处理完成统计:
[INFO]   成功: 5 个文件
[INFO]   失败: 0 个文件
[INFO]   总计: 5 个文件
[INFO]   成功率: 100.0%
```

### 部分失败
```
[INFO] 找到 5 个文件需要处理
[INFO] ✅ 成功处理: test_files/ncm/song1.ncm
[INFO] ❌ 处理失败 test_files/ncm/song2.ncm: 不支持的文件类型
[INFO] ✅ 成功处理: test_files/kgm/song3.kgm

[WARN] 处理过程中遇到 1 个错误:
[WARN]   处理失败 test_files/ncm/song2.ncm: 不支持的文件类型

[INFO] 处理完成统计:
[INFO]   成功: 4 个文件
[INFO]   失败: 1 个文件
[INFO]   总计: 5 个文件
[INFO]   成功率: 80.0%
```

## 验证输出

### 检查输出目录结构
```
output/
├── ncm/
│   ├── song1.mp3  # 或 .flac/.m4a，取决于检测到的格式
│   └── song1.lrc  # 如果保留歌词
├── kgm/
│   └── song3.mp3
└── qmc/
    ├── song4.flac
    └── song5.flac
```

### 验证文件完整性
1. 检查输出文件大小是否合理
2. 尝试播放音频文件
3. 检查歌词文件是否正确复制

## 性能测试

### 大文件测试
```bash
# 测试大文件处理性能
time muffin_um large_files -o output -v

# 测试不同缓冲区大小的影响
time muffin_um large_files -o output -B 4194304 -v   # 4MB
time muffin_um large_files -o output -B 8388608 -v   # 8MB
time muffin_um large_files -o output -B 16777216 -v  # 16MB
```

### 大量文件测试
```bash
# 测试处理大量小文件
muffin_um many_small_files -o output -v
```

## 错误处理测试

### 权限错误
```bash
# 尝试写入只读目录
muffin_um test_files -o /readonly/directory -v
```

### 磁盘空间不足
```bash
# 在空间不足的分区上测试
muffin_um large_files -o /small/partition -v
```

### 无效文件
```bash
# 测试损坏的加密文件
muffin_um corrupted_files -o output -v
```

## 边界情况测试

### 空文件
```bash
# 测试空文件处理
muffin_um empty_files -o output -v
```

### 特殊字符文件名
```bash
# 测试包含特殊字符的文件名
muffin_um "special chars" -o output -v
```

### 深层目录结构
```bash
# 测试深层嵌套目录
muffin_um deep_nested -o output -v
```
