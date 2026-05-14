use clap::Parser;
use log::{error, info};
use std::path::PathBuf;
use std::process::exit;
use std::time::Instant;

mod buffered_decrypt;
mod decryptor;
mod processor;

/// muffin_um - 批量解密加密音频文件工具
/// 
/// 支持多种加密格式的音频文件批量解密，包括：
/// - NCM (网易云音乐)
/// - KGM (酷狗音乐)
/// - Migu3D (咪咕音乐)
/// - JOOX (JOOX音乐)
/// - QMC (QQ音乐)
/// - QTFM (蜻蜓FM)
/// - Xiami (虾米音乐)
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

    /// 是否保留歌词文件（默认：true）
    #[arg(short, long, default_value_t = true)]
    keep_lyrics: bool,

    /// 显示详细信息，日志输出要求美观
    #[arg(short, long, action = clap::ArgAction::SetTrue)]
    verbose: bool,

    /// 缓冲区大小，默认4MB
    #[arg(short = 'B', long, default_value_t = 4 * 1024 * 1024)]
    buffer_size: usize,
}

fn main() {
    // 初始化日志
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Info) // 默认 INFO 以上
        .init();

    let cli = Cli::parse();
    let start = Instant::now();

    // 设置源目录
    let source_dir = cli.source_dir.unwrap_or_else(|| PathBuf::from("."));

    // 验证源目录存在
    if !source_dir.exists() {
        error!("源目录不存在: {}", source_dir.display());
        exit(1);
    }

    if !source_dir.is_dir() {
        error!("源路径不是目录: {}", source_dir.display());
        exit(1);
    }

    // 创建处理器
    let processor = processor::Processor::new(
        source_dir,
        cli.output_dir,
        cli.keep_lyrics,
        cli.verbose,
        cli.buffer_size,
    );

    // 执行处理
    let result = processor.process();

    let duration = start.elapsed();

    match result {
        Ok(()) => {
            if cli.verbose {
                info!("处理完成，耗时: {:?}", duration);
            }
            exit(0);
        }
        Err(err) => {
            error!("处理失败: {}", err);
            if cli.verbose {
                error!("耗时: {:?}", duration);
            }
            exit(1);
        }
    }
}
