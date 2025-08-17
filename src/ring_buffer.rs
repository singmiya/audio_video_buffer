use std::{collections::VecDeque, sync::{Arc, Condvar, Mutex, MutexGuard}};

use crate::frame::MediaFrame;
use crate::error::BufferError;

// 将条件变量移出RingBufferInner结构体
struct RingBufferInner {
    capacity: usize,
    buffer: VecDeque<MediaFrame>,
}

// 条件变量作为RingBuffer的字段
#[derive(Clone)]
pub struct RingBuffer {
    inner: Arc<Mutex<RingBufferInner>>,
    not_empty: Arc<Condvar>,
    not_full: Arc<Condvar>,
}

impl RingBuffer {
    /// 创建新缓冲区
    pub fn new(capacity: usize) -> Self {
        Self {
            inner: Arc::new(Mutex::new(RingBufferInner {
                capacity,
                buffer: VecDeque::with_capacity(capacity),
            })),
            not_empty: Arc::new(Condvar::new()),
            not_full: Arc::new(Condvar::new()),
        }
    }

    /// 推送帧到缓冲区（零拷贝）
    pub fn push_frame(&self, frame: MediaFrame) -> Result<(), BufferError> {
        // 获取互斥锁
        let mut guard = self.inner.lock()?;
        
        // 等待缓冲区有空间
        while guard.buffer.len() >= guard.capacity {
            // 使用条件变量等待，条件变量现在是RingBuffer的字段
            guard = self.not_full.wait(guard)?;
        }
        
        // 添加帧到缓冲区
        guard.buffer.push_back(frame);
        
        // 通知等待数据的线程
        self.not_empty.notify_one();
        
        Ok(())
    }
    
    /// 从缓冲区取出帧（零拷贝）
    pub fn pop_frame(&self) -> Result<MediaFrame, BufferError> {
        // 获取互斥锁
        let mut guard = self.inner.lock()?;
        
        // 等待缓冲区有数据
        while guard.buffer.is_empty() {
            // 使用条件变量等待，条件变量现在是RingBuffer的字段
            guard = self.not_empty.wait(guard)?;
        }
        
        // 从缓冲区取出帧
        let frame = guard.buffer.pop_front()
            .ok_or(BufferError::BufferEmpty)?;
        
        // 通知等待空间的线程
        self.not_full.notify_one();
        
        Ok(frame)
    }

    /// 尝试无阻塞地获取帧
    pub fn try_pop_frame(&self) -> Option<MediaFrame> {
        let mut inner = self.inner.lock().ok()?;
        inner.buffer.pop_front()
    }

    /// 获取当前缓冲区中的帧数量
    pub fn len(&self) -> usize {
        self.inner.lock().ok().map_or(0, |inner| inner.buffer.len())
    }

    /// 获取缓冲区容量
    pub fn capacity(&self) -> usize {
        self.inner.lock().ok().map_or(0, |inner| inner.capacity)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 检查缓冲区是否已满
    pub fn is_full(&self) -> bool {
        self.inner.lock().ok()
            .map_or(false, |inner| inner.buffer.len() >= inner.capacity)
    }
}