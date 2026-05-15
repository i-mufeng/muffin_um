use anyhow::{bail, Context, Result};
use base64::Engine;
use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom, Write};
use std::path::Path;
use um_audio::AudioType;
use umc_joox::decrypt::JooxDecipher;

use crate::buffered_decrypt::buffered_decrypt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum XmFormat {
    Qtfm,
    #[value(name = "xmly-pc")]
    XmlyPc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum ConflictStrategy {
    Skip,
    Overwrite,
    Rename,
}

#[derive(Debug, Clone)]
pub struct DecryptorOptions {
    pub buffer_size: usize,
    pub qmc_ekey: Option<String>,
    pub qtfm_device_key: Option<[u8; 0x10]>,
    pub qtfm_device: Option<String>,
    pub joox_device_guid: Option<String>,
    pub xm_format: XmFormat,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileType {
    NCM,
    KGM,
    Migu3D,
    JOOX,
    QMCv1,
    QMCv2,
    QTFM,
    Xiami,
    XMLYAndroidX2M,
    XMLYAndroidX3M,
    XMLYPc,
    Unknown,
}

impl FileType {
    pub fn from_extension(ext: &str, xm_format: XmFormat) -> Self {
        match ext.to_lowercase().as_str() {
            "ncm" => FileType::NCM,
            "kgm" => FileType::KGM,
            "mg3d" => FileType::Migu3D,
            "joox" => FileType::JOOX,
            "qmcflac" | "qmc0" => FileType::QMCv1,
            "mflac" | "mgg" => FileType::QMCv2,
            "xm" => match xm_format {
                XmFormat::Qtfm => FileType::QTFM,
                XmFormat::XmlyPc => FileType::XMLYPc,
            },
            "x2m" => FileType::XMLYAndroidX2M,
            "x3m" => FileType::XMLYAndroidX3M,
            _ => FileType::Unknown,
        }
    }

    pub fn get_output_extension(&self, detected_audio_type: &AudioType) -> String {
        detected_audio_type.as_str().to_string()
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            FileType::NCM => "网易云音乐",
            FileType::KGM => "酷狗音乐",
            FileType::Migu3D => "咪咕音乐",
            FileType::JOOX => "JOOX 音乐",
            FileType::QMCv1 => "QQ 音乐(QMCv1)",
            FileType::QMCv2 => "QQ 音乐(QMCv2)",
            FileType::QTFM => "蜻蜓 FM",
            FileType::Xiami => "虾米音乐",
            FileType::XMLYAndroidX2M => "喜马拉雅 Android X2M",
            FileType::XMLYAndroidX3M => "喜马拉雅 Android X3M",
            FileType::XMLYPc => "喜马拉雅 PC XM",
            FileType::Unknown => "未知格式",
        }
    }
}

fn read_qmc_ekey(ekey: &str) -> Result<Vec<u8>> {
    let ekey = ekey.trim();
    if let Some(raw_key) = ekey.strip_prefix("decrypted:") {
        return Ok(decode_base64(raw_key)?);
    }

    Ok(umc_qmc::ekey::decrypt(ekey)?)
}

fn decode_base64(value: &str) -> Result<Vec<u8>> {
    base64::engine::general_purpose::STANDARD
        .decode(value)
        .context("base64 解码失败")
}

pub struct Decryptor {
    file_type: FileType,
    options: DecryptorOptions,
}

impl Decryptor {
    pub fn new(file_type: FileType, options: DecryptorOptions) -> Self {
        Self { file_type, options }
    }

    pub fn decrypt_file(&self, input_path: &Path, output_path: &Path) -> Result<()> {
        let mut file_input = File::open(input_path)
            .with_context(|| format!("无法打开输入文件: {}", input_path.display()))?;

        match &self.file_type {
            FileType::NCM => self.decrypt_ncm(&mut file_input, output_path)?,
            FileType::KGM => self.decrypt_kgm(&mut file_input, output_path)?,
            FileType::Migu3D => self.decrypt_migu3d(&mut file_input, output_path)?,
            FileType::JOOX => self.decrypt_joox(&mut file_input, output_path)?,
            FileType::QMCv1 => self.decrypt_qmc1(&mut file_input, output_path)?,
            FileType::QMCv2 => self.decrypt_qmc2(&mut file_input, output_path)?,
            FileType::QTFM => self.decrypt_qtfm(input_path, &mut file_input, output_path)?,
            FileType::Xiami => self.decrypt_xiami(&mut file_input, output_path)?,
            FileType::XMLYAndroidX2M => {
                self.decrypt_xmly_android(&mut file_input, output_path, umc_xmly::android::FileType::X2M)?
            }
            FileType::XMLYAndroidX3M => {
                self.decrypt_xmly_android(&mut file_input, output_path, umc_xmly::android::FileType::X3M)?
            }
            FileType::XMLYPc => self.decrypt_xmly_pc(&mut file_input, output_path)?,
            FileType::Unknown => bail!("不支持的文件类型"),
        }

        Ok(())
    }

    fn decrypt_ncm(&self, file_input: &mut File, output_path: &Path) -> Result<()> {
        let ncm = umc_ncm::header::NCMFile::new_from_readable(file_input)?;
        file_input.seek(SeekFrom::Start(ncm.audio_data_offset as u64))?;
        let mut file_output = File::create(output_path)?;

        buffered_decrypt(
            file_input,
            &mut file_output,
            self.options.buffer_size,
            |buffer, offset| {
                ncm.decrypt(buffer, offset);
            },
        )?;

        Ok(())
    }

    fn decrypt_kgm(&self, file_input: &mut File, output_path: &Path) -> Result<()> {
        let header = umc_kgm::header::Header::from_reader(file_input)?;
        let mut file_output = File::create(output_path)?;

        let cipher = umc_kgm::Decipher::new(&header)?;

        buffered_decrypt(
            file_input,
            &mut file_output,
            self.options.buffer_size,
            |buffer, offset| {
                cipher.decrypt(buffer, offset);
            },
        )?;

        Ok(())
    }

    fn decrypt_migu3d(&self, file_input: &mut File, output_path: &Path) -> Result<()> {
        let mut file_output = File::create(output_path)?;

        let mut header_buffer = vec![0u8; 1024];
        file_input.read_exact(&mut header_buffer)?;
        file_input.seek(SeekFrom::Start(0))?;

        let key = umc_mg3d::guess_key(&header_buffer)
            .ok_or_else(|| anyhow::anyhow!("无法猜测 Migu3D 密钥"))?;
        let cipher = umc_mg3d::Decipher::new_from_final_key(&key)?;

        buffered_decrypt(
            file_input,
            &mut file_output,
            self.options.buffer_size,
            |buffer, offset| {
                cipher.decrypt(buffer, offset);
            },
        )?;

        Ok(())
    }

    fn decrypt_joox(&self, file_input: &mut File, output_path: &Path) -> Result<()> {
        let device_guid = self
            .options
            .joox_device_guid
            .as_deref()
            .ok_or_else(|| anyhow::anyhow!("JOOX 需要 --joox-device-guid，已拒绝使用假设备 GUID"))?;

        let mut header_buffer = vec![0u8; 0x0c];
        file_input.read_exact(&mut header_buffer)?;
        let header = umc_joox::header::Header::from_buffer(&header_buffer, device_guid)?;
        file_input.seek(SeekFrom::Start(header.audio_start_offset as u64))?;

        let mut file_output = File::create(output_path)?;
        let block_size = header.get_audio_block_size();
        let mut buffer = vec![0u8; block_size];
        let mut written = 0u64;

        while written < header.original_file_len {
            file_input
                .read_exact(&mut buffer)
                .with_context(|| "JOOX 音频数据在完整 block 前结束")?;
            let decrypted = header.decrypt_audio_block(&mut buffer)?;
            if decrypted.is_empty() {
                bail!("JOOX block 解密后没有输出数据");
            }

            let remaining = (header.original_file_len - written) as usize;
            let write_len = remaining.min(decrypted.len());
            file_output.write_all(&decrypted[..write_len])?;
            written += write_len as u64;
        }

        Ok(())
    }

    fn decrypt_qmc1(&self, file_input: &mut File, output_path: &Path) -> Result<()> {
        let mut file_output = File::create(output_path)?;

        buffered_decrypt(
            file_input,
            &mut file_output,
            self.options.buffer_size,
            umc_qmc::v1::decrypt,
        )?;

        Ok(())
    }

    fn decrypt_qmc2(&self, file_input: &mut File, output_path: &Path) -> Result<()> {
        let input_size = file_input.metadata()?.len();
        let detection_len = umc_qmc::footer::INITIAL_DETECTION_LEN as u64;
        if input_size < detection_len {
            bail!("QMCv2 文件太小，无法读取 metadata footer");
        }

        let mut footer_detection_buffer = vec![0u8; umc_qmc::footer::INITIAL_DETECTION_LEN];
        file_input.seek(SeekFrom::End(-(umc_qmc::footer::INITIAL_DETECTION_LEN as i64)))?;
        file_input.read_exact(&mut footer_detection_buffer)?;
        file_input.seek(SeekFrom::Start(0))?;

        let metadata = match umc_qmc::footer::from_byte_slice(&footer_detection_buffer) {
            Ok(Some(metadata)) => metadata,
            Ok(None) => bail!("QMCv2 未找到 metadata footer，无法安全获取 ekey"),
            Err(err) => bail!("QMCv2 metadata footer 解析失败: {err}"),
        };

        let footer_len = metadata.size as u64;
        if footer_len > input_size {
            bail!("QMCv2 metadata footer 长度超过文件大小");
        }

        let key = match metadata.ekey.or_else(|| self.options.qmc_ekey.clone()) {
            Some(ekey) => read_qmc_ekey(&ekey)?,
            None => vec![
                0x77, 0x48, 0x32, 0x73, 0xDE, 0xF2, 0xC0, 0xC8, 0x95, 0xEC, 0xF8, 0xDC, 0x50, 0x6A,
                0xD5, 0x7D,
            ],
        };
        let cipher = umc_qmc::QMCv2Cipher::new(key)?;
        let mut file_output = File::create(output_path)?;

        let reader = BufReader::with_capacity(self.options.buffer_size, file_input);
        let mut reader = reader.take(input_size - footer_len);

        buffered_decrypt(
            &mut reader,
            &mut file_output,
            self.options.buffer_size,
            |buffer, offset| {
                cipher.decrypt(buffer, offset);
            },
        )?;

        Ok(())
    }

    fn decrypt_qtfm(&self, input_path: &Path, file_input: &mut File, output_path: &Path) -> Result<()> {
        let device_key = self.make_qtfm_device_key()?;
        let file_name = input_path
            .file_name()
            .ok_or_else(|| anyhow::anyhow!("无法获取 QTFM 输入文件名"))?
            .to_string_lossy();
        let iv = umc_qtfm::nonce::make_decipher_iv(file_name.as_bytes())?;
        let cipher = umc_qtfm::Decipher::new(&device_key, &iv);
        let mut file_output = File::create(output_path)?;

        buffered_decrypt(
            file_input,
            &mut file_output,
            self.options.buffer_size,
            |buffer, offset| {
                cipher.decrypt(buffer, offset);
            },
        )?;

        Ok(())
    }

    fn make_qtfm_device_key(&self) -> Result<[u8; 0x10]> {
        if let Some(device_key) = self.options.qtfm_device_key {
            return Ok(device_key);
        }

        let device = self
            .options
            .qtfm_device
            .as_deref()
            .ok_or_else(|| anyhow::anyhow!("QTFM 需要 --qtfm-device-key 或 --qtfm-device，已拒绝使用假设备 key"))?;
        let parts = device.split(',').collect::<Vec<_>>();
        if parts.len() != 6 {
            bail!("--qtfm-device 需要 6 段 CSV：product,device,manufacturer,brand,board,model");
        }

        Ok(umc_qtfm::secret::make_device_secret(
            parts[0], parts[1], parts[2], parts[3], parts[4], parts[5],
        ))
    }

    fn decrypt_xiami(&self, file_input: &mut File, output_path: &Path) -> Result<()> {
        let mut header_buffer = vec![0u8; 0x10];
        file_input.read_exact(&mut header_buffer)?;
        file_input.seek(SeekFrom::Start(0))?;

        let xiami_file = umc_xiami::XiamiFile::from_header(&header_buffer)?;
        let mut file_output = File::create(output_path)?;

        buffered_decrypt(
            file_input,
            &mut file_output,
            self.options.buffer_size,
            |buffer, _| {
                xiami_file.decrypt(buffer);
            },
        )?;

        Ok(())
    }

    fn decrypt_xmly_android(
        &self,
        file_input: &mut File,
        output_path: &Path,
        android_type: umc_xmly::android::FileType,
    ) -> Result<()> {
        let mut file_output = File::create(output_path)?;
        let mut header = [0u8; 0x400];
        file_input.read_exact(&mut header)?;
        umc_xmly::android::decrypt_android(android_type, &mut header);
        file_output.write_all(&header)?;
        io::copy(file_input, &mut file_output)?;

        Ok(())
    }

    fn decrypt_xmly_pc(&self, file_input: &mut File, output_path: &Path) -> Result<()> {
        let mut file_output = File::create(output_path)?;
        let mut header = vec![0u8; 1024];
        file_input.read_exact(&mut header)?;
        let xm_file = match umc_xmly::pc::Header::from_buffer(&header) {
            Ok(header) => header,
            Err(umc_xmly::XmlyError::MetadataTooSmall(required)) => {
                let old_size = header.len();
                header.resize(required, 0);
                file_input.read_exact(&mut header[old_size..])?;
                umc_xmly::pc::Header::from_buffer(&header)?
            }
            Err(err) => bail!("XMLY PC metadata 解析失败: {err}"),
        };

        file_output.write_all(xm_file.copy_m4a_header().as_slice())?;
        file_input.seek(SeekFrom::Start(xm_file.data_start_offset as u64))?;
        let mut encrypted_header = vec![0u8; xm_file.encrypted_header_size];
        file_input.read_exact(&mut encrypted_header)?;
        file_output.write_all(xm_file.decrypt(&mut encrypted_header)?)?;
        io::copy(file_input, &mut file_output)?;

        Ok(())
    }
}
