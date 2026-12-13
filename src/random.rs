use anyhow::Result;
use std::{
    fs::File,
    io::{Error as StdError, Read},
};
use thiserror::Error;

#[allow(unused)]
#[derive(Debug, Error)]
pub enum IORngError {
    #[error("Succcess")]
    Success,
    #[error("Count not open origin file (/dev/urandom)")]
    OriginFileOpenError(#[source] StdError),
    #[error("Count not read from origin file (/dev/urandom)")]
    OriginFileReadError(#[source] StdError),
    #[error("Could not get Random bytes ")]
    RandomByteError(#[source] Box<IORngError>),
    #[error("A call to BCryptGenRandom failed with code {status}")]
    WindowsRandomCall { status: i32 },
}

const IORNG_BUFFER_SIZE: usize = 1024;

#[derive(Debug)]
#[allow(unused)]
pub struct IORng {
    handle: Option<File>,
    seek: usize,
    buffer: Vec<u8>,
    offset: usize,
}

#[cfg(target_os = "windows")] //TODO: change to windows
#[link(name = "bcrypt")]
unsafe extern "system" {
    fn BCryptGenRandom(
        h_algorithm: *mut core::ffi::c_void,
        buffer: *mut u8,
        buffer_len: u32,
        flags: u32,
    ) -> i32; // NTSTATUS
}

#[cfg(target_os = "windows")]
fn fill_random(buffer: &mut Vec<u8>) -> Result<(), IORngError> {
    const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 0x0000_0002;

    let len = match u32::try_from(buffer.len()) {
        Ok(s) => s,
        Err(_) => return Err(IORngError::WindowsRandomCall { status: -1 }),
    };

    // Null algorithm handle is required with the system-preferred RNG flag.
    let status = unsafe {
        BCryptGenRandom(
            core::ptr::null_mut(),
            buffer.as_mut_ptr(),
            len,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };

    if status >= 0 {
        Ok(())
    } else {
        Err(IORngError::WindowsRandomCall { status: status })
    }
}

#[allow(unused)]
pub trait Rng<E>
where
    E: Into<anyhow::Error> + Sync + Send + 'static,
{
    fn rand_u8(&mut self) -> Result<u8, E>;
    fn rand_u16(&mut self) -> Result<u16, E> {
        let h = self.rand_u8()? as u16;
        let l = self.rand_u8()? as u16;
        Ok((h << 8) | l)
    }
    fn rand_u32(&mut self) -> Result<u32, E> {
        let hh = self.rand_u8()? as u32;
        let hl = self.rand_u8()? as u32;
        let lh = self.rand_u8()? as u32;
        let ll = self.rand_u8()? as u32;
        Ok((hh << 24) | (hl << 16) | (lh << 8) | ll)
    }
    fn rand_u64(&mut self) -> Result<u64, E> {
        let h = self.rand_u32()? as u64;
        let l = self.rand_u32()? as u64;
        Ok((h << 32) | l)
    }
    fn rand_i8(&mut self) -> Result<i8, E> {
        Ok((self.rand_u8()? & 0x7f) as i8)
    }
    fn rand_i16(&mut self) -> Result<i16, E> {
        Ok((self.rand_u16()? & 0x7fff) as i16)
    }
    fn rand_i32(&mut self) -> Result<i32, E> {
        Ok((self.rand_u32()? & 0x7fff_ffff) as i32)
    }
    fn rand_i64(&mut self) -> Result<i64, E> {
        Ok((self.rand_u64()? & 0x7fff_ffff_ffff_ffff) as i64)
    }
    fn rand_f32(&mut self) -> Result<f32, E> {
        let mantissa = self.rand_u32()? & 0x7fffff;
        let exp = 127u32 << 23;
        let scaffold = exp | mantissa;
        let float = f32::from_bits(scaffold);
        Ok(float - 1.0)
    }
    fn rand_f64(&mut self) -> Result<f64, E> {
        let mantissa = self.rand_u64()? & 0xfffffffffffff;
        let exp = 1023u64 << 52;
        let scaffold = exp | mantissa;
        let float = f64::from_bits(scaffold);
        Ok(float - 1.0)
    }
}

#[allow(unused)]
impl IORng {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    pub fn new() -> Result<IORng> {
        const PATH: &str = "/dev/urandom";
        let mut rand_file = File::open(PATH).map_err(IORngError::OriginFileOpenError)?;
        let mut buffer = vec![0u8; IORNG_BUFFER_SIZE];
        rand_file
            .read_exact(&mut buffer)
            .map_err(IORngError::OriginFileReadError)?;
        Ok(IORng {
            handle: Some(rand_file),
            seek: 0usize,
            buffer: buffer,
            offset: 0usize,
        })
    }

    #[cfg(target_os = "windows")] //TODO: change to windows
    pub fn new() -> Result<IORng> {
        let mut buffer = vec![0u8; IORNG_BUFFER_SIZE];
        fill_random(&mut buffer)?;
        Ok(IORng {
            handle: None,
            seek: 0usize,
            buffer: buffer,
            offset: 0usize,
        })
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    pub fn advance_buffer(&mut self) -> Result<(), IORngError> {
        self.handle
            .as_ref()
            .unwrap()
            .read_exact(&mut self.buffer)
            .map_err(IORngError::OriginFileReadError)
    }

    #[cfg(target_os = "windows")] //TODO: change to windows
    pub fn advance_buffer(&mut self) -> Result<(), IORngError> {
        fill_random(&mut self.buffer)?;
        Ok(())
    }
}

impl Rng<anyhow::Error> for IORng {
    fn rand_u8(&mut self) -> Result<u8> {
        if self.seek >= self.buffer.len() {
            self.advance_buffer()
                .map_err(|e| IORngError::RandomByteError(Box::new(e)))?;
            self.seek = 0;
        }
        let num = self.buffer[self.seek];
        self.seek += 1;
        Ok(num)
    }

    fn rand_i8(&mut self) -> Result<i8> {
        if self.seek >= self.buffer.len() {
            self.advance_buffer()
                .map_err(|e| IORngError::RandomByteError(Box::new(e)))?;
            self.seek = 0;
        }
        let num = (self.buffer[self.seek]) & 0x7f;
        self.seek += 1;
        Ok(num as i8)
    }

    fn rand_u16(&mut self) -> Result<u16> {
        if self.seek + 1 >= self.buffer.len() {
            self.advance_buffer()
                .map_err(|e| IORngError::RandomByteError(Box::new(e)))?;
            self.seek = 0;
        }
        let bytes: [u8; 2] = self.buffer[self.seek..self.seek + 2]
            .try_into()
            .expect("Manually took 2 bytes...");
        let num = u16::from_le_bytes(bytes);
        self.seek += 2;
        Ok(num)
    }

    fn rand_i16(&mut self) -> Result<i16> {
        if self.seek + 1 >= self.buffer.len() {
            self.advance_buffer()
                .map_err(|e| IORngError::RandomByteError(Box::new(e)))?;
            self.seek = 0;
        }
        let bytes: [u8; 2] = self.buffer[self.seek..self.seek + 2]
            .try_into()
            .expect("Manually took 2 bytes...");
        let num = (u16::from_le_bytes(bytes) & 0x7fff) as i16;
        self.seek += 2;
        Ok(num)
    }

    fn rand_u32(&mut self) -> Result<u32> {
        if self.seek + 3 >= self.buffer.len() {
            self.advance_buffer()
                .map_err(|e| IORngError::RandomByteError(Box::new(e)))?;
            self.seek = 0;
        }
        let bytes: [u8; 4] = self.buffer[self.seek..self.seek + 4]
            .try_into()
            .expect("Manually took 4 bytes...");
        let num = u32::from_le_bytes(bytes);
        self.seek += 4;
        Ok(num)
    }

    fn rand_i32(&mut self) -> Result<i32> {
        if self.seek + 3 >= self.buffer.len() {
            self.advance_buffer()
                .map_err(|e| IORngError::RandomByteError(Box::new(e)))?;
            self.seek = 0;
        }
        let bytes: [u8; 4] = self.buffer[self.seek..self.seek + 4]
            .try_into()
            .expect("Manually took 4 bytes...");
        let num = (u32::from_le_bytes(bytes) & 0x7fff_ffff) as i32;
        self.seek += 4;
        Ok(num)
    }

    fn rand_u64(&mut self) -> Result<u64> {
        if self.seek + 7 >= self.buffer.len() {
            self.advance_buffer()
                .map_err(|e| IORngError::RandomByteError(Box::new(e)))?;
            self.seek = 0;
        }
        let bytes: [u8; 8] = self.buffer[self.seek..self.seek + 8]
            .try_into()
            .expect("Manually took 2 bytes...");
        let num = u64::from_le_bytes(bytes);
        self.seek += 8;
        Ok(num)
    }

    fn rand_i64(&mut self) -> Result<i64> {
        if self.seek + 7 >= self.buffer.len() {
            self.advance_buffer()
                .map_err(|e| IORngError::RandomByteError(Box::new(e)))?;
            self.seek = 0;
        }
        let bytes: [u8; 8] = self.buffer[self.seek..self.seek + 8]
            .try_into()
            .expect("Manually took 4 bytes...");
        let num = (u64::from_le_bytes(bytes) & 0x7fff_ffff_ffff_ffff) as i64;
        self.seek += 8;
        Ok(num)
    }
}
