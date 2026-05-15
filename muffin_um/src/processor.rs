use anyhow::{bail, Context, Result};
use indicatif::{ProgressBar, ProgressStyle};
use log::{debug, error, info, warn};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use um_audio::{AudioError, AudioType};
use walkdir::WalkDir;

use crate::decryptor::{ConflictStrategy, Decryptor, DecryptorOptions, FileType};

const MAX_AUDIO_HEADER_DETECTION_SIZE: usize = 1024 * 1024;

pub struct ProcessorOptions {
    pub keep_lyrics: bool,
    pub verbose: bool,
    pub on_conflict: ConflictStrategy,
    pub allow_output_in_source: bool,
    pub dry_run: bool,
    pub filter: Option<String>,
    pub decryptor_options: DecryptorOptions,
}

pub struct Processor {
    source_dir: PathBuf,
    output_dir: PathBuf,
    options: ProcessorOptions,
}

impl Processor {
    pub fn new(source_dir: PathBuf, output_dir: PathBuf, options: ProcessorOptions) -> Self {
        Self {
            source_dir,
            output_dir,
            options,
        }
    }

    pub fn process(&self) -> Result<()> {
        if self.options.verbose {
            info!("开始批量解密音频文件");
            info!("源目录: {}", self.source_dir.display());
            info!("输出目录: {}", self.output_dir.display());
            info!(
                "保留歌词文件: {}",
                if self.options.keep_lyrics { "是" } else { "否" }
            );
            info!(
                "缓冲区大小: {} MB",
                self.options.decryptor_options.buffer_size / 1024 / 1024
            );
        }

        fs::create_dir_all(&self.output_dir)
            .with_context(|| format!("无法创建输出目录: {}", self.output_dir.display()))?;
        self.ensure_output_not_in_source()?;

        let mut stats = ProcessingStats::new();
        let files = self.collect_files(&mut stats)?;
        if files.is_empty() {
            info!("未找到需要处理的加密音频文件");
            self.print_stats(&stats);
            if stats.scan_failed > 0 {
                bail!("扫描过程中遇到 {} 个错误", stats.scan_failed);
            }
            return Ok(());
        }

        info!("找到 {} 个加密音频文件", files.len());

        let progress_bar = if !self.options.verbose {
            let pb = ProgressBar::new(files.len() as u64);
            pb.set_style(
                ProgressStyle::default_bar()
                    .template("[{elapsed_precise}] {bar:40.cyan/blue} {pos:>7}/{len:7} {msg}")
                    .expect("进度条模板格式正确")
                    .progress_chars("█▉▊▋▌▍▎▏"),
            );
            pb.set_message("准备开始...");
            Some(pb)
        } else {
            None
        };

        let mut errors = Vec::new();

        for (file_path, file_type) in files {
            if self.options.verbose {
                let file_name = file_path
                    .file_name()
                    .map(|name| name.to_string_lossy())
                    .unwrap_or_else(|| file_path.as_os_str().to_string_lossy());
                info!("开始处理: {} ({})", file_name, file_type.display_name());
            } else if let Some(pb) = &progress_bar {
                let file_name = file_path
                    .file_name()
                    .map(|name| name.to_string_lossy())
                    .unwrap_or_else(|| file_path.as_os_str().to_string_lossy());
                pb.set_message(format!("处理: {}", file_name));
            }

            match self.process_single_file(&file_path, &file_type) {
                Ok(ProcessOutcome::Success { output_path }) => {
                    stats.success += 1;
                    if self.options.verbose {
                        info!("解密成功: {} -> {}", file_path.display(), output_path.display());
                    }
                }
                Ok(ProcessOutcome::Skipped { output_path, reason }) => {
                    stats.skipped += 1;
                    if self.options.verbose {
                        info!(
                            "跳过: {} -> {} ({})",
                            file_path.display(),
                            output_path.display(),
                            reason
                        );
                    }
                }
                Err(err) => {
                    stats.failed += 1;
                    let error_msg = format!("处理失败 {}: {}", file_path.display(), err);
                    error!("{}", error_msg);
                    errors.push(error_msg);
                }
            }

            if let Some(pb) = &progress_bar {
                pb.inc(1);
            }
        }

        if let Some(pb) = progress_bar {
            pb.finish_with_message("处理完成");
        }

        self.print_stats(&stats);

        if !errors.is_empty() {
            warn!("处理过程中遇到 {} 个文件错误:", errors.len());
            for error in errors {
                warn!("    {}", error);
            }
        }

        let total_failed = stats.failed + stats.scan_failed;
        if total_failed > 0 {
            bail!("{} 个文件处理失败，{} 个扫描错误", stats.failed, stats.scan_failed);
        }

        Ok(())
    }

    fn collect_files(&self, stats: &mut ProcessingStats) -> Result<Vec<(PathBuf, FileType)>> {
        let mut files = Vec::new();
        let supported_extensions = [
            "ncm", "kgm", "mg3d", "joox", "qmcflac", "qmc0", "mflac", "mgg", "xm", "x2m", "x3m",
        ];

        for entry in WalkDir::new(&self.source_dir) {
            let entry = match entry {
                Ok(entry) => entry,
                Err(err) => {
                    stats.scan_failed += 1;
                    warn!("扫描目录时出错: {}", err);
                    continue;
                }
            };

            if !entry.file_type().is_file() {
                continue;
            }

            let path = entry.path();
            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                let ext = ext.to_lowercase();
                if supported_extensions.contains(&ext.as_str()) {
                    if let Some(ref filter) = self.options.filter {
                        if ext != filter.to_lowercase() {
                            continue;
                        }
                    }
                    let file_type = FileType::from_extension(
                        &ext,
                        self.options.decryptor_options.xm_format,
                    );
                    if file_type != FileType::Unknown {
                        files.push((path.to_path_buf(), file_type));
                    }
                }
            }
        }

        files.sort_by(|left, right| left.0.cmp(&right.0));
        Ok(files)
    }

    fn process_single_file(&self, file_path: &Path, file_type: &FileType) -> Result<ProcessOutcome> {
        if self.options.dry_run {
            let relative_path = file_path
                .strip_prefix(&self.source_dir)
                .context("无法计算相对路径")?;
            let output_path = self.output_dir.join(relative_path);
            return Ok(ProcessOutcome::Skipped {
                output_path,
                reason: "预览模式".to_string(),
            });
        }

        let relative_path = file_path
            .strip_prefix(&self.source_dir)
            .context("无法计算相对路径")?;
        let output_path = self.output_dir.join(relative_path);

        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("无法创建输出子目录: {}", parent.display()))?;
        }

        let temp_output_path = output_path.with_extension(format!(
            "{}.muffin_um.tmp",
            output_path
                .extension()
                .and_then(|ext| ext.to_str())
                .unwrap_or("out")
        ));

        let result = self.process_single_file_inner(file_path, file_type, &output_path, &temp_output_path);
        if result.is_err() && temp_output_path.exists() {
            if let Err(err) = fs::remove_file(&temp_output_path) {
                warn!("清理临时文件失败 {}: {}", temp_output_path.display(), err);
            }
        }

        result
    }

    fn process_single_file_inner(
        &self,
        file_path: &Path,
        file_type: &FileType,
        output_path: &Path,
        temp_output_path: &Path,
    ) -> Result<ProcessOutcome> {
        if temp_output_path.exists() {
            fs::remove_file(temp_output_path)
                .with_context(|| format!("无法清理旧临时文件: {}", temp_output_path.display()))?;
        }

        let decryptor = Decryptor::new(
            file_type.clone(),
            self.options.decryptor_options.clone(),
        );
        decryptor.decrypt_file(file_path, temp_output_path)?;

        let detected_audio_type = self.detect_audio_type(temp_output_path)?;
        let new_ext = file_type.get_output_extension(&detected_audio_type);
        let final_output_path = build_final_output_path(output_path, &new_ext);
        let final_output_path = match self.resolve_output_conflict(&final_output_path)? {
            OutputConflictResolution::Use(path) => path,
            OutputConflictResolution::Skip(path) => {
                fs::remove_file(temp_output_path).with_context(|| {
                    format!("无法删除已跳过文件的临时输出: {}", temp_output_path.display())
                })?;
                return Ok(ProcessOutcome::Skipped {
                    output_path: path,
                    reason: "输出文件已存在，冲突策略为 skip".to_string(),
                });
            }
        };

        fs::rename(temp_output_path, &final_output_path).with_context(|| {
            format!(
                "无法重命名临时文件 {} -> {}",
                temp_output_path.display(),
                final_output_path.display()
            )
        })?;

        if self.options.keep_lyrics {
            if let Err(err) = self.process_lyrics_file(file_path, &final_output_path) {
                warn!("歌词文件处理失败 {}: {}", file_path.display(), err);
            }
        }

        Ok(ProcessOutcome::Success {
            output_path: final_output_path,
        })
    }

    fn detect_audio_type(&self, file_path: &Path) -> Result<AudioType> {
        let mut file = fs::File::open(file_path)
            .with_context(|| format!("无法打开待检测音频文件: {}", file_path.display()))?;
        let mut header_buffer = vec![0u8; 4096];
        let mut len = 0usize;

        loop {
            if len == header_buffer.len() {
                let next_len = (header_buffer.len() * 2).min(MAX_AUDIO_HEADER_DETECTION_SIZE);
                if next_len == header_buffer.len() {
                    bail!("无法在 {} 字节内识别解密后的音频格式", MAX_AUDIO_HEADER_DETECTION_SIZE);
                }
                header_buffer.resize(next_len, 0);
            }

            let n = file.read(&mut header_buffer[len..])?;
            if n == 0 {
                bail!("解密后的文件太小或格式无法识别: {}", file_path.display());
            }
            len += n;

            match um_audio::detect_audio_type(&header_buffer[..len]) {
                Ok(AudioType::Unknown) => {
                    if len >= MAX_AUDIO_HEADER_DETECTION_SIZE {
                        bail!("解密后的文件不是可识别的音频格式: {}", file_path.display());
                    }
                }
                Ok(audio_type) => {
                    if self.options.verbose {
                        debug!("检测到音频格式: {}", audio_type);
                    }
                    return Ok(audio_type);
                }
                Err(AudioError::NeedMoreHeader(required)) => {
                    if required > MAX_AUDIO_HEADER_DETECTION_SIZE {
                        bail!(
                            "音频头需要 {} 字节，超过检测上限 {} 字节",
                            required,
                            MAX_AUDIO_HEADER_DETECTION_SIZE
                        );
                    }
                    if required > header_buffer.len() {
                        header_buffer.resize(required, 0);
                    }
                }
            }
        }
    }

    fn ensure_output_not_in_source(&self) -> Result<()> {
        if self.options.allow_output_in_source {
            return Ok(());
        }

        let source_dir = self
            .source_dir
            .canonicalize()
            .with_context(|| format!("无法规范化源目录: {}", self.source_dir.display()))?;
        let output_dir = self
            .output_dir
            .canonicalize()
            .with_context(|| format!("无法规范化输出目录: {}", self.output_dir.display()))?;

        if output_dir == source_dir || output_dir.starts_with(&source_dir) {
            bail!(
                "输出目录不能等于或位于源目录内: {}；如确认需要这样做，请添加 --allow-output-in-source",
                self.output_dir.display()
            );
        }

        Ok(())
    }

    fn resolve_output_conflict(&self, path: &Path) -> Result<OutputConflictResolution> {
        if !path.exists() {
            return Ok(OutputConflictResolution::Use(path.to_path_buf()));
        }

        match self.options.on_conflict {
            ConflictStrategy::Skip => Ok(OutputConflictResolution::Skip(path.to_path_buf())),
            ConflictStrategy::Overwrite => {
                fs::remove_file(path)
                    .with_context(|| format!("无法覆盖已存在输出文件: {}", path.display()))?;
                Ok(OutputConflictResolution::Use(path.to_path_buf()))
            }
            ConflictStrategy::Rename => Ok(OutputConflictResolution::Use(next_available_path(path))),
        }
    }

    fn process_lyrics_file(&self, audio_file_path: &Path, output_audio_path: &Path) -> Result<()> {
        let Some(stem) = audio_file_path.file_stem() else {
            return Ok(());
        };
        let Some(input_parent) = audio_file_path.parent() else {
            return Ok(());
        };
        let Some(output_parent) = output_audio_path.parent() else {
            return Ok(());
        };
        let Some(output_stem) = output_audio_path.file_stem() else {
            return Ok(());
        };

        let lrc_path = input_parent.join(format!("{}.lrc", stem.to_string_lossy()));
        if !lrc_path.exists() {
            return Ok(());
        }

        let output_lrc_path = output_parent.join(format!("{}.lrc", output_stem.to_string_lossy()));
        if output_lrc_path.exists() {
            if self.options.verbose {
                debug!("跳过已存在的歌词文件: {}", output_lrc_path.display());
            }
            return Ok(());
        }

        fs::copy(&lrc_path, &output_lrc_path).with_context(|| {
            format!(
                "无法复制歌词文件 {} -> {}",
                lrc_path.display(),
                output_lrc_path.display()
            )
        })?;

        if self.options.verbose {
            debug!("复制歌词文件: {}", output_lrc_path.display());
        }

        Ok(())
    }

    fn print_stats(&self, stats: &ProcessingStats) {
        info!("处理完成统计:");
        info!("  成功: {} 个文件", stats.success);
        info!("  跳过: {} 个文件", stats.skipped);
        info!("  失败: {} 个文件", stats.failed);
        info!("  扫描错误: {} 个", stats.scan_failed);
        info!(
            "  总计: {} 个文件",
            stats.success + stats.skipped + stats.failed
        );

        if stats.failed > 0 {
            let attempted = stats.success + stats.failed;
            if attempted > 0 {
                let success_rate = (stats.success as f64 / attempted as f64) * 100.0;
                info!("  成功率: {:.1}%", success_rate);
            }
        } else if stats.success > 0 {
            info!("全部成功");
        }
    }
}

fn build_final_output_path(output_path: &Path, new_ext: &str) -> PathBuf {
    match (output_path.parent(), output_path.file_stem()) {
        (Some(parent), Some(stem)) => parent.join(format!("{}.{}", stem.to_string_lossy(), new_ext)),
        _ => output_path.with_extension(new_ext),
    }
}

fn next_available_path(path: &Path) -> PathBuf {
    if !path.exists() {
        return path.to_path_buf();
    }

    let parent = path.parent().unwrap_or_else(|| Path::new(""));
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy())
        .unwrap_or_else(|| "output".into());
    let extension = path.extension().map(|extension| extension.to_string_lossy());

    for index in 1usize.. {
        let file_name = match &extension {
            Some(extension) => format!("{} ({}).{}", stem, index, extension),
            None => format!("{} ({})", stem, index),
        };
        let candidate = parent.join(file_name);
        if !candidate.exists() {
            return candidate;
        }
    }

    unreachable!()
}

#[derive(Debug)]
enum OutputConflictResolution {
    Use(PathBuf),
    Skip(PathBuf),
}

#[derive(Debug)]
enum ProcessOutcome {
    Success { output_path: PathBuf },
    Skipped { output_path: PathBuf, reason: String },
}

#[derive(Debug)]
struct ProcessingStats {
    success: usize,
    failed: usize,
    skipped: usize,
    scan_failed: usize,
}

impl ProcessingStats {
    fn new() -> Self {
        Self {
            success: 0,
            failed: 0,
            skipped: 0,
            scan_failed: 0,
        }
    }
}
