use anyhow::{bail, Context};
use clap::Parser;
use log::{error, info};
use std::path::PathBuf;
use std::time::Instant;

mod buffered_decrypt;
mod decryptor;
mod processor;

use decryptor::{ConflictStrategy, DecryptorOptions, XmFormat};
use processor::ProcessorOptions;

/// muffin_um - 批量解密加密音频文件工具
///
/// 支持多种加密格式的音频文件批量解密，包括：
/// - NCM (网易云音乐)
/// - KGM (酷狗音乐)
/// - JOOX (JOOX音乐)
/// - QMC (QQ音乐)
/// - QTFM (蜻蜓FM)
/// - XMLY (喜马拉雅)
#[derive(Parser)]
#[command(name = "muffin_um")]
#[command(version = "0.1.0")]
#[command(about = "批量解密加密音频文件工具")]
pub struct Cli {
    /// 源目录路径（可选，默认为当前目录）
    #[arg(name = "source_dir")]
    source_dir: Option<PathBuf>,

    /// 目标目录路径，默认为当前目录
    #[arg(short, long, default_value = ".")]
    output_dir: PathBuf,

    /// 不复制同名歌词文件
    #[arg(long = "no-keep-lyrics", action = clap::ArgAction::SetTrue)]
    no_keep_lyrics: bool,

    /// 显示详细信息
    #[arg(short, long, action = clap::ArgAction::SetTrue)]
    verbose: bool,

    /// 缓冲区大小，默认4MB
    #[arg(short = 'B', long, default_value_t = 4 * 1024 * 1024)]
    buffer_size: usize,

    /// 蜻蜓 FM 设备 key，16 字节 hex 字符串
    #[arg(long = "qtfm-device-key")]
    qtfm_device_key: Option<String>,

    /// QMCv2 ekey；支持原始 ekey 或 decrypted:<base64_raw_key>
    #[arg(long = "qmc-ekey")]
    qmc_ekey: Option<String>,

    /// 输出文件冲突策略
    #[arg(long = "on-conflict", value_enum, default_value_t = ConflictStrategy::Skip)]
    on_conflict: ConflictStrategy,

    /// 允许输出目录等于或位于源目录内
    #[arg(long = "allow-output-in-source", action = clap::ArgAction::SetTrue)]
    allow_output_in_source: bool,

    /// 蜻蜓 FM 设备信息，格式：product,device,manufacturer,brand,board,model
    #[arg(long = "qtfm-device")]
    qtfm_device: Option<String>,

    /// JOOX 设备 GUID
    #[arg(long = "joox-device-guid")]
    joox_device_guid: Option<String>,

    /// .xm 文件格式归属
    #[arg(long = "xm-format", value_enum, default_value_t = XmFormat::Qtfm)]
    xm_format: XmFormat,

    /// 预览模式，不实际解密文件
    #[arg(long = "dry-run", action = clap::ArgAction::SetTrue)]
    dry_run: bool,

    /// 按文件类型过滤，如 ncm、kgm、qmcflac 等
    #[arg(long = "filter")]
    filter: Option<String>,
}

fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Info)
        .init();

    let cli = Cli::parse();
    let start = Instant::now();

    if cli.buffer_size == 0 {
        bail!("缓冲区大小必须大于 0");
    }

    let qtfm_device_key = match cli.qtfm_device_key.as_deref() {
        Some(key) => Some(parse_hex_16(key).context("无效的 --qtfm-device-key")?),
        None => None,
    };

    let source_dir = cli.source_dir.unwrap_or_else(|| PathBuf::from("."));

    if !source_dir.exists() {
        bail!("源目录不存在: {}", source_dir.display());
    }

    if !source_dir.is_dir() {
        bail!("源路径不是目录: {}", source_dir.display());
    }

    let decryptor_options = DecryptorOptions {
        buffer_size: cli.buffer_size,
        qmc_ekey: cli.qmc_ekey,
        qtfm_device_key,
        qtfm_device: cli.qtfm_device,
        joox_device_guid: cli.joox_device_guid,
        xm_format: cli.xm_format,
    };
    let options = ProcessorOptions {
        keep_lyrics: !cli.no_keep_lyrics,
        verbose: cli.verbose,
        on_conflict: cli.on_conflict,
        allow_output_in_source: cli.allow_output_in_source,
        dry_run: cli.dry_run,
        filter: cli.filter,
        decryptor_options,
    };

    let processor = processor::Processor::new(source_dir, cli.output_dir, options);
    let result = processor.process();

    let duration = start.elapsed();

    match result {
        Ok(()) => {
            info!("处理完成，耗时: {:?}", duration);
            Ok(())
        }
        Err(err) => {
            error!("处理失败: {}", err);
            error!("耗时: {:?}", duration);
            Err(err)
        }
    }
}

fn parse_hex_16(value: &str) -> anyhow::Result<[u8; 0x10]> {
    let value = value.trim();
    if value.len() != 32 {
        anyhow::bail!("必须是 32 个 hex 字符");
    }

    let mut result = [0u8; 0x10];
    for (index, chunk) in value.as_bytes().chunks_exact(2).enumerate() {
        let text = std::str::from_utf8(chunk)?;
        result[index] = u8::from_str_radix(text, 16)?;
    }

    Ok(result)
}
