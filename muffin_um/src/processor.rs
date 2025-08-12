use anyhow::{Context, Result};
use indicatif::{ProgressBar, ProgressStyle};
use log::{debug, error, info, warn};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::decryptor::{Decryptor, FileType};

pub struct Processor {
    source_dir: PathBuf,
    output_dir: PathBuf,
    keep_lyrics: bool,
    verbose: bool,
    buffer_size: usize,
}

impl Processor {
    pub fn new(
        source_dir: PathBuf,
        output_dir: PathBuf,
        keep_lyrics: bool,
        verbose: bool,
        buffer_size: usize,
    ) -> Self {
        Self {
            source_dir,
            output_dir,
            keep_lyrics,
            verbose,
            buffer_size,
        }
    }

    pub fn process(&self) -> Result<()> {
        if self.verbose {
            info!("🚀 开始批量解密音频文件");
            info!("📂 源目录: {}", self.source_dir.display());
            info!("📁 输出目录: {}", self.output_dir.display());
            info!("📝 保留歌词文件: {}", if self.keep_lyrics { "是" } else { "否" });
            info!("💾 缓冲区大小: {} MB", self.buffer_size / 1024 / 1024);
        }

        // 确保输出目录存在
        fs::create_dir_all(&self.output_dir)?;

        // 统计文件
        let files = self.collect_files()?;
        if files.is_empty() {
            info!("🔍 未找到需要处理的加密音频文件");
            return Ok(());
        }

        info!("🔍 找到 {} 个加密音频文件", files.len());

        // 创建进度条（仅在非详细模式下显示）
        let progress_bar = if !self.verbose {
            let pb = ProgressBar::new(files.len() as u64);
            pb.set_style(
                ProgressStyle::default_bar()
                    .template("[{elapsed_precise}] {bar:40.cyan/blue} {pos:>7}/{len:7} {msg}")
                    .unwrap()
                    .progress_chars("█▉▊▋▌▍▎▏"),
            );
            pb.set_message("准备开始...");
            Some(pb)
        } else {
            None
        };

        let mut stats = ProcessingStats::new();
        let mut errors = Vec::new();

        for (file_path, file_type) in files {
            if self.verbose {
                let file_name = file_path.file_name().unwrap().to_string_lossy();
                let file_type_str = match file_type {
                    FileType::NCM => "网易云音乐",
                    FileType::KGM => "酷狗音乐",
                    FileType::QMCv1 => "QQ音乐(QMCv1)",
                    FileType::QMCv2 => "QQ音乐(QMCv2)",
                    FileType::QTFM => "蜻蜓FM",
                    FileType::XMLY => "喜马拉雅",
                    FileType::JOOX => "JOOX音乐",
                    FileType::Migu3D => "咪咕音乐",
                    FileType::Xiami => "虾米音乐",
                    FileType::Unknown => "未知格式",
                };
                info!("🎵 开始处理: {} ({})", file_name, file_type_str);
            } else {
                // 非详细模式下更新进度条
                if let Some(pb) = &progress_bar {
                    let file_name = file_path.file_name().unwrap().to_string_lossy();
                    pb.set_message(format!("处理: {}", file_name));
                }
            }

            match self.process_single_file(&file_path, &file_type) {
                Ok(()) => {
                    stats.success += 1;
                }
                Err(e) => {
                    if e.to_string() == "SKIP" {
                        stats.skipped += 1;
                    } else {
                        stats.failed += 1;
                        let error_msg = format!("处理失败 {}: {}", file_path.display(), e);
                        error!("❌ {}", error_msg);
                        errors.push(error_msg);
                    }
                }
            }

            // 更新进度条
            if let Some(pb) = &progress_bar {
                pb.inc(1);
            }
        }

        // 完成进度条
        if let Some(pb) = progress_bar {
            pb.finish_with_message("处理完成");
        }

        // 输出统计信息
        self.print_stats(&stats);

        if !errors.is_empty() {
            warn!("⚠️  处理过程中遇到 {} 个错误:", errors.len());
            for error in errors {
                warn!("    {}", error);
            }
        }

        Ok(())
    }

    fn collect_files(&self) -> Result<Vec<(PathBuf, FileType)>> {
        let mut files = Vec::new();
        let supported_extensions = [
            "ncm", "kgm", "joox", "qmcflac", "qmc0", "mflac", "mgg", "xm", "x2m", "x3m",
        ];

        for entry in WalkDir::new(&self.source_dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            let path = entry.path();
            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if supported_extensions.contains(&ext.to_lowercase().as_str()) {
                    let file_type = FileType::from_extension(ext);
                    if file_type != FileType::Unknown {
                        files.push((path.to_path_buf(), file_type));
                    }
                }
            }
        }

        Ok(files)
    }

    fn process_single_file(&self, file_path: &Path, file_type: &FileType) -> Result<()> {
        // 计算相对路径
        let relative_path = file_path
            .strip_prefix(&self.source_dir)
            .context("无法计算相对路径")?;

        // 创建输出路径
        let output_path = self.output_dir.join(relative_path);
        
        // 确保输出目录存在
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)?;
        }

        // 先解密到临时文件
        let temp_output_path = output_path.with_extension("temp");
        let decryptor = Decryptor::new(file_type.clone(), self.buffer_size);
        decryptor.decrypt_file(file_path, &temp_output_path)?;

        // 检测解密后的音频类型
        let detected_audio_type = self.detect_audio_type(&temp_output_path)?;
        let new_ext = file_type.get_output_extension(detected_audio_type);

        // 创建最终输出路径
        let final_output_path = if let Some(stem) = output_path.file_stem() {
            output_path
                .parent()
                .unwrap()
                .join(format!("{}.{}", stem.to_string_lossy(), new_ext))
        } else {
            output_path.with_extension(new_ext)
        };

        // 检查目标文件是否已存在
        if final_output_path.exists() {
            if self.verbose {
                let input_name = file_path.file_name().unwrap().to_string_lossy();
                let output_name = final_output_path.file_name().unwrap().to_string_lossy();
                info!("⏭️  跳过已存在: {} → {}", input_name, output_name);
            }
            // 删除临时文件
            let _ = fs::remove_file(&temp_output_path);
            // 返回特殊结果表示跳过
            return Err(anyhow::anyhow!("SKIP"));
        }

        // 重命名临时文件到最终位置
        fs::rename(&temp_output_path, &final_output_path)?;

        if self.verbose {
            let input_name = file_path.file_name().unwrap().to_string_lossy();
            let output_name = final_output_path.file_name().unwrap().to_string_lossy();
            info!("✅ 解密成功: {} → {}", input_name, output_name);
        }

        // 处理歌词文件
        if self.keep_lyrics {
            self.process_lyrics_file(file_path, &final_output_path)?;
        }

        Ok(())
    }

    fn detect_audio_type(&self, file_path: &Path) -> Result<Option<um_audio::AudioType>> {
        // 读取文件头检测音频类型
        let mut file = fs::File::open(file_path)?;
        let mut header_buffer = vec![0u8; 1024];
        
        match file.read_exact(&mut header_buffer) {
            Ok(_) => {
                let detected_audio_type = um_audio::detect_audio_type(&header_buffer).ok();
                if self.verbose {
                    if let Some(ref audio_type) = detected_audio_type {
                        debug!("🎼 检测到音频格式: {}", audio_type);
                    } else {
                        debug!("🎼 使用默认音频格式");
                    }
                }
                Ok(detected_audio_type)
            }
            Err(_) => {
                if self.verbose {
                    debug!("文件太小，无法检测音频类型，使用默认格式");
                }
                Ok(None)
            }
        }
    }

    fn process_lyrics_file(&self, audio_file_path: &Path, output_audio_path: &Path) -> Result<()> {
        // 查找同名的 .lrc 文件
        if let Some(stem) = audio_file_path.file_stem() {
            let lrc_path = audio_file_path.parent().unwrap().join(format!("{}.lrc", stem.to_string_lossy()));
            
            if lrc_path.exists() {
                let output_lrc_path = output_audio_path
                    .parent()
                    .unwrap()
                    .join(format!("{}.lrc", output_audio_path.file_stem().unwrap().to_string_lossy()));
                
                // 检查目标歌词文件是否已存在
                if output_lrc_path.exists() {
                    if self.verbose {
                        let lrc_name = lrc_path.file_name().unwrap().to_string_lossy();
                        debug!("⏭️  跳过已存在的歌词文件: {}", lrc_name);
                    }
                } else {
                    fs::copy(&lrc_path, &output_lrc_path)?;
                    
                    if self.verbose {
                        let lrc_name = lrc_path.file_name().unwrap().to_string_lossy();
                        debug!("📝 复制歌词文件: {}", lrc_name);
                    }
                }
            }
        }

        Ok(())
    }

    fn print_stats(&self, stats: &ProcessingStats) {
        info!("📊 处理完成统计:");
        info!("  ✅ 成功: {} 个文件", stats.success);
        info!("  ⏭️  跳过: {} 个文件", stats.skipped);
        info!("  ❌ 失败: {} 个文件", stats.failed);
        info!("  📁 总计: {} 个文件", stats.success + stats.skipped + stats.failed);
        
        if stats.failed > 0 {
            let success_rate = (stats.success as f64 / (stats.success + stats.failed) as f64) * 100.0;
            info!("  📈 成功率: {:.1}%", success_rate);
        } else if stats.success > 0 {
            info!("  🎉 全部成功！");
        }
    }
}

#[derive(Debug)]
struct ProcessingStats {
    success: usize,
    failed: usize,
    skipped: usize,
}

impl ProcessingStats {
    fn new() -> Self {
        Self {
            success: 0,
            failed: 0,
            skipped: 0,
        }
    }
}
