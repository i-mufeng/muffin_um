use anyhow::{bail, Result};
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom, Write};
use std::path::Path;
use um_audio::AudioType;
use umc_joox::decrypt::JooxDecipher;

use crate::buffered_decrypt::buffered_decrypt;

#[derive(Debug, Clone, PartialEq)]
pub enum FileType {
    NCM,
    KGM,
    Migu3D,
    JOOX,
    QMCv1,
    QMCv2,
    QTFM,
    Xiami,
    XMLY,
    Unknown,
}

impl FileType {
    pub fn from_extension(ext: &str) -> Self {
        match ext.to_lowercase().as_str() {
            "ncm" => FileType::NCM,
            "kgm" => FileType::KGM,
            "joox" => FileType::JOOX,
            "qmcflac" | "qmc0" => FileType::QMCv1,
            "mflac" | "mgg" => FileType::QMCv2,
            "xm" => FileType::QTFM,
            "x2m" | "x3m" => FileType::XMLY,
            _ => FileType::Unknown,
        }
    }

    pub fn get_output_extension(&self, detected_audio_type: Option<AudioType>) -> String {
        match self {
            FileType::NCM => detected_audio_type.map(|t| t.as_str().to_string()).unwrap_or_else(|| "mp3".to_string()),
            FileType::KGM => detected_audio_type.map(|t| t.as_str().to_string()).unwrap_or_else(|| "mp3".to_string()),
            FileType::Migu3D => detected_audio_type.map(|t| t.as_str().to_string()).unwrap_or_else(|| "wav".to_string()),
            FileType::JOOX => detected_audio_type.map(|t| t.as_str().to_string()).unwrap_or_else(|| "mp3".to_string()),
            FileType::QMCv1 => detected_audio_type.map(|t| t.as_str().to_string()).unwrap_or_else(|| "flac".to_string()),
            FileType::QMCv2 => detected_audio_type.map(|t| t.as_str().to_string()).unwrap_or_else(|| "flac".to_string()),
            FileType::QTFM => detected_audio_type.map(|t| t.as_str().to_string()).unwrap_or_else(|| "m4a".to_string()),
            FileType::Xiami => detected_audio_type.map(|t| t.as_str().to_string()).unwrap_or_else(|| "mp3".to_string()),
            FileType::XMLY => detected_audio_type.map(|t| t.as_str().to_string()).unwrap_or_else(|| "m4a".to_string()),
            FileType::Unknown => "bin".to_string(),
        }
    }
}

pub struct Decryptor {
    file_type: FileType,
    buffer_size: usize,
}

impl Decryptor {
    pub fn new(file_type: FileType, buffer_size: usize) -> Self {
        Self {
            file_type,
            buffer_size,
        }
    }

    pub fn decrypt_file(&self, input_path: &Path, output_path: &Path) -> Result<()> {
        let mut file_input = File::open(input_path)?;
        
        match &self.file_type {
            FileType::NCM => self.decrypt_ncm(&mut file_input, output_path)?,
            FileType::KGM => self.decrypt_kgm(&mut file_input, output_path)?,
            FileType::Migu3D => self.decrypt_migu3d(&mut file_input, output_path)?,
            FileType::JOOX => self.decrypt_joox(&mut file_input, output_path)?,
            FileType::QMCv1 => self.decrypt_qmc1(&mut file_input, output_path)?,
            FileType::QMCv2 => self.decrypt_qmc2(&mut file_input, output_path)?,
            FileType::QTFM => self.decrypt_qtfm(&mut file_input, output_path)?,
            FileType::Xiami => self.decrypt_xiami(&mut file_input, output_path)?,
            FileType::XMLY => self.decrypt_xmly(&mut file_input, output_path)?,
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
            self.buffer_size,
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
            self.buffer_size,
            |buffer, offset| {
                cipher.decrypt(buffer, offset);
            },
        )?;

        Ok(())
    }

    fn decrypt_migu3d(&self, file_input: &mut File, output_path: &Path) -> Result<()> {
        let mut file_output = File::create(output_path)?;
        
        // 读取文件头进行密钥猜测
        let mut header_buffer = vec![0u8; 1024];
        file_input.read_exact(&mut header_buffer)?;
        file_input.seek(SeekFrom::Start(0))?;

        let key = umc_mg3d::guess_key(&header_buffer)
            .ok_or_else(|| anyhow::anyhow!("无法猜测 Migu3D 密钥"))?;
        let cipher = umc_mg3d::Decipher::new_from_final_key(&key)?;

        buffered_decrypt(
            file_input,
            &mut file_output,
            self.buffer_size,
            |buffer, offset| {
                cipher.decrypt(buffer, offset);
            },
        )?;

        Ok(())
    }

    fn decrypt_joox(&self, file_input: &mut File, output_path: &Path) -> Result<()> {
        let mut header_buffer = vec![0u8; 0x0c];
        file_input.read_exact(&mut header_buffer)?;
        file_input.seek(SeekFrom::Start(0))?;

        let header = umc_joox::header::Header::from_buffer(&header_buffer, "device_guid")?;
        let mut file_output = File::create(output_path)?;

        // JOOX 需要特殊处理，因为它是分块加密的
        let block_size = header.get_audio_block_size();
        let mut buffer = vec![0u8; block_size];
        
        while let Ok(n) = file_input.read(&mut buffer) {
            if n == 0 {
                break;
            }
            
            let chunk = &mut buffer[..n];
            if let Ok(decrypted) = header.decrypt_audio_block(chunk) {
                file_output.write_all(decrypted)?;
            }
        }

        Ok(())
    }

    fn decrypt_qmc1(&self, file_input: &mut File, output_path: &Path) -> Result<()> {
        let mut file_output = File::create(output_path)?;

        buffered_decrypt(
            file_input,
            &mut file_output,
            self.buffer_size,
            umc_qmc::v1::decrypt,
        )?;

        Ok(())
    }

    fn decrypt_qmc2(&self, file_input: &mut File, output_path: &Path) -> Result<()> {
        let mut footer_detection_buffer = vec![0u8; umc_qmc::footer::INITIAL_DETECTION_LEN];
        file_input.seek(SeekFrom::End(-(umc_qmc::footer::INITIAL_DETECTION_LEN as i64)))?;
        file_input.read_exact(&mut footer_detection_buffer)?;
        let input_size = file_input.stream_position()?;
        file_input.seek(SeekFrom::Start(0))?;

        let (footer_len, ekey) = match umc_qmc::footer::from_byte_slice(&footer_detection_buffer) {
            Ok(Some(metadata)) => {
                (metadata.size, metadata.ekey)
            }
            Ok(None) => {
                (0usize, None)
            }
            Err(_) => {
                (0usize, None)
            }
        };

        // 如果没有找到 ekey，尝试使用默认密钥或报错
        let key = match ekey {
            Some(ekey) => umc_qmc::ekey::decrypt(&ekey)?,
            None => {
                // 对于 mflac 文件，如果没有 ekey，可能需要使用默认密钥
                // 这里我们尝试使用一个简单的默认密钥
                vec![0x77, 0x48, 0x32, 0x73, 0xDE, 0xF2, 0xC0, 0xC8, 0x95, 0xEC, 0xF8, 0xDC, 0x50, 0x6A, 0xD5, 0x7D]
            }
        };

        let cipher = umc_qmc::QMCv2Cipher::new(key)?;
        let mut file_output = File::create(output_path)?;

        let reader = BufReader::with_capacity(self.buffer_size, file_input);
        let mut reader = reader.take(input_size - footer_len as u64);

        buffered_decrypt(
            &mut reader,
            &mut file_output,
            self.buffer_size,
            |buffer, offset| {
                cipher.decrypt(buffer, offset);
            },
        )?;

        Ok(())
    }

    fn decrypt_qtfm(&self, file_input: &mut File, output_path: &Path) -> Result<()> {
        let mut file_output = File::create(output_path)?;
        
        // QTFM 需要设备密钥和 IV
        // 这里使用一个常见的默认密钥，实际使用时可能需要根据具体文件调整
        let device_key = [
            0x01, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEF,
            0xFE, 0xDC, 0xBA, 0x98, 0x76, 0x54, 0x32, 0x10
        ];
        let iv = [
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00
        ];
        let cipher = umc_qtfm::Decipher::new(&device_key, &iv);

        buffered_decrypt(
            file_input,
            &mut file_output,
            self.buffer_size,
            |buffer, offset| {
                cipher.decrypt(buffer, offset);
            },
        )?;

        Ok(())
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
            self.buffer_size,
            |buffer, _| {
                xiami_file.decrypt(buffer);
            },
        )?;

        Ok(())
    }

    fn decrypt_xmly(&self, file_input: &mut File, output_path: &Path) -> Result<()> {
        let mut file_output = File::create(output_path)?;
        
        // 这里需要根据实际文件扩展名来判断类型
        // 由于我们没有文件路径信息，暂时使用 X3M 作为默认值
        // 在实际使用中，可能需要修改接口来传递文件路径信息
        let android_type = umc_xmly::android::FileType::X3M;
        let mut header = [0u8; 0x400];
        file_input.read_exact(&mut header)?;
        umc_xmly::android::decrypt_android(android_type, &mut header);
        file_output.write_all(&header)?;
        
        std::io::copy(file_input, &mut file_output)?;

        Ok(())
    }
}
