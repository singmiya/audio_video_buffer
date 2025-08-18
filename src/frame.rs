use std::{sync::Arc};

use crate::error::{validate_audio_frame, validate_video_frame, FrameValidationError};

#[derive(Clone)]
pub enum MediaFrame {
    Audio(AudioFrame),
    Video(VideoFrame),
}

#[derive(Clone)]
pub struct AudioFrame {
    data: Arc<[u8]>, // 使用Arc实现共享所有权
    sample_rate: u32,
    channels: u8,
}

impl AudioFrame {
    // 创建新音频帧（零拷贝）
    pub fn new(data: Vec<u8>, sample_rate: u32, channels: u8) -> Result<Self, FrameValidationError> {
        validate_audio_frame(&data, sample_rate, channels)?;

        // 将Vec转换为Arc<[u8]>，避免拷贝
        let data = data.into_boxed_slice().into();
        Ok(Self {
            data: data,
            sample_rate,
            channels,
        })
    }
    pub fn data(&self) -> &[u8] {
        &self.data
    }
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn channels(&self) -> u8 {
        self.channels
    }
}

/// 视频帧结构
#[derive(Clone)]
pub struct VideoFrame {
    data: Arc<[u8]>,
    width: u32,
    height: u32,
    format: VideoFormat,
}

#[derive(Debug, Clone, Copy)]
pub enum VideoFormat {
    YUV420P,
    RGB24,
    RGBA,
}

impl VideoFrame {
    // 创建新的视频帧（零拷贝）
    pub fn new(data: Vec<u8>, width: u32, height: u32, format: VideoFormat) -> Result<Self, FrameValidationError> {
        validate_video_frame(&data, width, height, format)?;
        let data = data.into_boxed_slice().into();
        Ok(Self {
            data,
            width,
            height,
            format,
        })
    }

    // 获取视频数据切片（无拷贝）
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn format(&self) -> VideoFormat {
        self.format
    }

    // 计算像素大小
    // fn calculate_size(&self) -> usize {
    //     match self.format {
    //         VideoFormat::YUV420P => (self.width * self.height * 3 / 2) as usize,
    //         VideoFormat::RGB24 => (self.width * self.height * 3) as usize,
    //         VideoFormat::RGBA => (self.width * self.height * 4) as usize,
    //     }
    // }
}

// impl Drop for VideoFrame {
//     fn drop(&mut self) {
//         let size = self.calculate_size();
//         unsafe {
//             let _ = Vec::from_raw_parts(self.data, size, size);
//         }
//     }
// }