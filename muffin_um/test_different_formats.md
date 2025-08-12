# 不同文件类型处理测试

## 测试目标

验证程序对不同加密音频格式的处理是否正确，确保：
1. 文件类型检测正确
2. 解密过程正常
3. 音频格式检测准确
4. 文件扩展名映射正确

## 测试用例

### 1. QQ音乐 QMCv1 (.qmcflac)
```bash
# 测试 QMCv1 格式
muffin_um test_qmc1 -o output -v
```
**预期结果**：
- 文件类型：QQ音乐(QMCv1)
- 输出格式：flac
- 音频检测：flac

### 2. QQ音乐 QMCv2 (.mflac)
```bash
# 测试 QMCv2 格式
muffin_um test_qmc2 -o output -v
```
**预期结果**：
- 文件类型：QQ音乐(QMCv2)
- 输出格式：flac
- 音频检测：flac

### 3. 网易云音乐 (.ncm)
```bash
# 测试 NCM 格式
muffin_um test_ncm -o output -v
```
**预期结果**：
- 文件类型：网易云音乐
- 输出格式：mp3/flac/m4a（根据检测结果）
- 音频检测：根据实际格式

### 4. 酷狗音乐 (.kgm)
```bash
# 测试 KGM 格式
muffin_um test_kgm -o output -v
```
**预期结果**：
- 文件类型：酷狗音乐
- 输出格式：mp3/flac/m4a（根据检测结果）
- 音频检测：根据实际格式

### 5. 蜻蜓FM (.xm)
```bash
# 测试 QTFM 格式
muffin_um test_qtfm -o output -v
```
**预期结果**：
- 文件类型：蜻蜓FM
- 输出格式：m4a
- 音频检测：m4a

### 6. 喜马拉雅 (.x2m/.x3m)
```bash
# 测试 XMLY 格式
muffin_um test_xmly -o output -v
```
**预期结果**：
- 文件类型：喜马拉雅
- 输出格式：m4a
- 音频检测：m4a

### 7. JOOX音乐 (.joox)
```bash
# 测试 JOOX 格式
muffin_um test_joox -o output -v
```
**预期结果**：
- 文件类型：JOOX音乐
- 输出格式：mp3
- 音频检测：mp3

## 错误处理测试

### 1. 不支持的文件格式
```bash
# 测试不支持的文件格式
muffin_um test_unsupported -o output -v
```
**预期结果**：
- 跳过不支持的文件
- 显示警告信息
- 不影响其他文件处理

### 2. 损坏的文件
```bash
# 测试损坏的加密文件
muffin_um test_corrupted -o output -v
```
**预期结果**：
- 显示错误信息
- 继续处理其他文件
- 统计失败数量

### 3. 空文件
```bash
# 测试空文件
muffin_um test_empty -o output -v
```
**预期结果**：
- 显示错误信息
- 继续处理其他文件

## 边界情况测试

### 1. 特殊字符文件名
```bash
# 测试包含特殊字符的文件名
muffin_um "test special chars" -o output -v
```
**预期结果**：
- 正确处理特殊字符
- 保持文件名完整性

### 2. 深层目录结构
```bash
# 测试深层嵌套目录
muffin_um test_deep_nested -o output -v
```
**预期结果**：
- 保持目录结构
- 正确创建输出目录

### 3. 大量文件
```bash
# 测试大量文件处理
muffin_um test_many_files -o output -v
```
**预期结果**：
- 内存使用合理
- 处理速度稳定
- 进度显示正常

## 性能测试

### 1. 大文件处理
```bash
# 测试大文件处理性能
time muffin_um test_large_files -o output -v
```
**预期结果**：
- 处理时间合理
- 内存使用稳定
- 无内存泄漏

### 2. 不同缓冲区大小
```bash
# 测试不同缓冲区大小的影响
muffin_um test_files -o output -B 1048576 -v   # 1MB
muffin_um test_files -o output -B 4194304 -v   # 4MB
muffin_um test_files -o output -B 16777216 -v  # 16MB
```
**预期结果**：
- 不同缓冲区大小都能正常工作
- 性能差异合理

## 日志输出验证

### 1. 详细模式输出
```bash
muffin_um test_files -o output -v
```
**预期输出格式**：
```
🚀 开始批量解密音频文件
📂 源目录: /path/to/source
📁 输出目录: /path/to/output
📝 保留歌词文件: 是
💾 缓冲区大小: 4 MB
🔍 找到 5 个加密音频文件

🎵 开始处理: song1.mflac (QQ音乐(QMCv2))
🎼 检测到音频格式: flac
✅ 解密成功: song1.mflac → song1.flac
📝 复制歌词文件: song1.lrc

📊 处理完成统计:
  ✅ 成功: 5 个文件
  ❌ 失败: 0 个文件
  📁 总计: 5 个文件
  🎉 全部成功！
```

### 2. 静默模式输出
```bash
muffin_um test_files -o output
```
**预期输出格式**：
```
🔍 找到 5 个加密音频文件
📊 处理完成统计:
  ✅ 成功: 5 个文件
  ❌ 失败: 0 个文件
  📁 总计: 5 个文件
  🎉 全部成功！
```

## 验证方法

### 1. 文件完整性检查
- 检查输出文件大小是否合理
- 验证音频文件是否可以播放
- 确认文件格式正确

### 2. 目录结构检查
- 验证输出目录结构是否与输入一致
- 检查歌词文件是否正确复制
- 确认文件扩展名映射正确

### 3. 错误处理检查
- 验证错误信息是否清晰
- 检查程序是否继续处理其他文件
- 确认统计信息准确

## 自动化测试脚本

```bash
#!/bin/bash

# 创建测试目录
mkdir -p test_files/{qmc1,qmc2,ncm,kgm,qtfm,xmly,joox,unsupported}

# 复制测试文件（需要实际的测试文件）
# cp test_qmc1/*.qmcflac test_files/qmc1/
# cp test_qmc2/*.mflac test_files/qmc2/
# ...

# 运行测试
echo "开始测试不同文件类型处理..."
muffin_um test_files -o test_output -v

# 检查结果
echo "检查处理结果..."
ls -la test_output/

# 验证文件格式
echo "验证文件格式..."
file test_output/*/*.flac
file test_output/*/*.mp3
file test_output/*/*.m4a
```

## 注意事项

1. **测试文件**：需要准备各种格式的实际测试文件
2. **环境要求**：确保有足够的磁盘空间和内存
3. **权限检查**：确保对测试目录有读写权限
4. **错误预期**：某些格式可能需要特定的密钥或设备信息
5. **性能基准**：记录正常情况下的性能指标作为基准
