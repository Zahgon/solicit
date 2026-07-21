
use std::io;
use std::mem;
use std::borrow::Cow;

use http::StreamId;

#[macro_escape]
macro_rules! unpack_octets_4 {
    ($buf:expr, $offset:expr, $tip:ty) => (
        (($buf[$offset + 0] as $tip) << 24) |
        (($buf[$offset + 1] as $tip) << 16) |
        (($buf[$offset + 2] as $tip) <<  8) |
        (($buf[$offset + 3] as $tip) <<  0)
    );
}

#[inline]
fn parse_stream_id(buf: &[u8]) -> u32 { panic!("STUB: not implemented") }

pub const FRAME_HEADER_LEN: usize = 9;

pub mod builder;
pub mod data;
pub mod headers;
pub mod rst_stream;
pub mod settings;
pub mod goaway;
pub mod ping;
pub mod window_update;

pub use self::builder::FrameBuilder;

pub use self::data::{DataFlag, DataFrame};

pub use self::headers::{HeadersFlag, HeadersFrame};
pub use self::rst_stream::RstStreamFrame;

pub use self::settings::{SettingsFlag, SettingsFrame, HttpSetting};
pub use self::goaway::GoawayFrame;
pub use self::ping::PingFrame;
pub use self::window_update::WindowUpdateFrame;

pub type FrameHeaderBuffer = [u8; 9];

pub type FrameHeader = (u32, u8, u8, u32);

pub fn unpack_header(header: &FrameHeaderBuffer) -> FrameHeader { panic!("STUB: not implemented") }

pub fn pack_header(header: &FrameHeader) -> FrameHeaderBuffer { panic!("STUB: not implemented") }

fn parse_padded_payload(payload: &[u8]) -> Option<(&[u8], u8)> { panic!("STUB: not implemented") }

pub trait FrameIR {
    
    fn serialize_into<B: FrameBuilder>(self, builder: &mut B) -> io::Result<()>;
}

pub trait Flag {
    
    fn bitmask(&self) -> u8;
}

pub struct NoFlag;
impl Flag for NoFlag {
    fn bitmask(&self) -> u8 { panic!("STUB: not implemented") }
}

pub trait Frame<'a>: Sized {
    
    type FlagType: Flag;

    fn from_raw(raw_frame: &'a RawFrame<'a>) -> Option<Self>;

    fn is_set(&self, flag: Self::FlagType) -> bool;
    
    fn get_stream_id(&self) -> StreamId;
    
    fn get_header(&self) -> FrameHeader;
}

#[derive(PartialEq)]
#[derive(Debug)]
#[derive(Clone)]
pub struct RawFrame<'a> {
    
    raw_content: Cow<'a, [u8]>,
}

impl<'a> RawFrame<'a> {
    
    pub fn parse(buf: &'a [u8]) -> Option<RawFrame<'a>> { panic!("STUB: not implemented") }

    #[inline]
    pub fn len(&self) -> usize { panic!("STUB: not implemented") }

    pub fn serialize(&self) -> Vec<u8> { panic!("STUB: not implemented") }

    pub fn header(&self) -> FrameHeader { panic!("STUB: not implemented") }

    pub fn payload(&self) -> &[u8] { panic!("STUB: not implemented") }
}

impl<'a> Into<Vec<u8>> for RawFrame<'a> {
    fn into(self) -> Vec<u8> { panic!("STUB: not implemented") }
}
impl<'a> AsRef<[u8]> for RawFrame<'a> {
    fn as_ref(&self) -> &[u8] { panic!("STUB: not implemented") }
}

impl<'a> From<Vec<u8>> for RawFrame<'a> {
    fn from(raw: Vec<u8>) -> RawFrame<'a> { panic!("STUB: not implemented") }
}
impl<'a> From<&'a [u8]> for RawFrame<'a> {
    fn from(raw: &'a [u8]) -> RawFrame<'a> { panic!("STUB: not implemented") }
}

impl<'a> FrameIR for RawFrame<'a> {
    fn serialize_into<B: FrameBuilder>(self, b: &mut B) -> io::Result<()> { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::{unpack_header, pack_header, RawFrame, FrameIR};
    use std::io;

    #[test]
    fn test_unpack_header() {
        {
            let header = [0; 9];
            assert_eq!((0, 0, 0, 0), unpack_header(&header));
        }
        {
            let header = [0, 0, 1, 2, 3, 0, 0, 0, 4];
            assert_eq!((1, 2, 3, 4), unpack_header(&header));
        }
        {
            let header = [0, 0, 1, 200, 100, 0, 0, 0, 4];
            assert_eq!((1, 200, 100, 4), unpack_header(&header));
        }
        {
            let header = [0, 0, 1, 0, 0, 0, 0, 0, 0];
            assert_eq!((1, 0, 0, 0), unpack_header(&header));
        }
        {
            let header = [0, 1, 0, 0, 0, 0, 0, 0, 0];
            assert_eq!((256, 0, 0, 0), unpack_header(&header));
        }
        {
            let header = [1, 0, 0, 0, 0, 0, 0, 0, 0];
            assert_eq!((256 * 256, 0, 0, 0), unpack_header(&header));
        }
        {
            let header = [0, 0, 0, 0, 0, 0, 0, 0, 1];
            assert_eq!((0, 0, 0, 1), unpack_header(&header));
        }
        {
            let header = [0xFF, 0xFF, 0xFF, 0, 0, 0, 0, 0, 1];
            assert_eq!(((1 << 24) - 1, 0, 0, 1), unpack_header(&header));
        }
        {
            let header = [0xFF, 0xFF, 0xFF, 0, 0, 1, 1, 1, 1];
            assert_eq!(((1 << 24) - 1, 0, 0, 1 + (1 << 8) + (1 << 16) + (1 << 24)),
                       unpack_header(&header));
        }
        {
            
            let header = [0, 0, 1, 0, 0, 0x80, 0, 0, 1];
            assert_eq!((1, 0, 0, 1), unpack_header(&header));
        }
    }

    #[test]
    fn test_pack_header() {
        {
            let header = [0; 9];
            assert_eq!(pack_header(&(0, 0, 0, 0)), header);
        }
        {
            let header = [0, 0, 1, 2, 3, 0, 0, 0, 4];
            assert_eq!(pack_header(&(1, 2, 3, 4)), header);
        }
        {
            let header = [0, 0, 1, 200, 100, 0, 0, 0, 4];
            assert_eq!(pack_header(&(1, 200, 100, 4)), header);
        }
        {
            let header = [0, 0, 1, 0, 0, 0, 0, 0, 0];
            assert_eq!(pack_header(&(1, 0, 0, 0)), header);
        }
        {
            let header = [0, 1, 0, 0, 0, 0, 0, 0, 0];
            assert_eq!(pack_header(&(256, 0, 0, 0)), header);
        }
        {
            let header = [1, 0, 0, 0, 0, 0, 0, 0, 0];
            assert_eq!(pack_header(&(256 * 256, 0, 0, 0)), header);
        }
        {
            let header = [0, 0, 0, 0, 0, 0, 0, 0, 1];
            assert_eq!(pack_header(&(0, 0, 0, 1)), header);
        }
        {
            let header = [0xFF, 0xFF, 0xFF, 0, 0, 0, 0, 0, 1];
            assert_eq!(pack_header(&((1 << 24) - 1, 0, 0, 1)), header);
        }
        {
            let header = [0xFF, 0xFF, 0xFF, 0, 0, 1, 1, 1, 1];
            let header_components = ((1 << 24) - 1, 0, 0, 1 + (1 << 8) + (1 << 16) + (1 << 24));
            assert_eq!(pack_header(&header_components), header);
        }
    }

    pub fn build_padded_frame_payload(data: &[u8], pad_len: u8) -> Vec<u8> {
        let sz = 1 + data.len() + pad_len as usize;
        let mut payload: Vec<u8> = Vec::with_capacity(sz);
        payload.push(pad_len);
        payload.extend(data.to_vec().into_iter());
        for _ in 0..pad_len {
            payload.push(0);
        }

        payload
    }

    #[test]
    fn test_raw_frame_from_vec_buffer_unchecked() {
        
        {
            let data = b"123";
            let header = (data.len() as u32, 0x1, 0, 1);
            let buf = {
                let mut buf = Vec::new();
                buf.extend(pack_header(&header).to_vec().into_iter());
                buf.extend(data.to_vec().into_iter());
                buf
            };
            let buf_clone = buf.clone();

            let raw = RawFrame::from(buf);

            assert_eq!(raw.header(), header);
            assert_eq!(raw.payload(), data);
            assert_eq!(raw.serialize(), buf_clone);
        }
        
        {
            let data = b"123";
            let header = (data.len() as u32, 0x1, 0, 1);
            let buf = {
                let mut buf = Vec::new();
                buf.extend(pack_header(&header).to_vec().into_iter());
                buf.extend(data.to_vec().into_iter());
                buf.extend(b"12345".to_vec().into_iter());
                buf
            };
            let buf_clone = buf.clone();

            let raw = RawFrame::from(buf);

            assert_eq!(raw.header(), header);
            assert_eq!(raw.payload(), b"12312345");
            assert_eq!(raw.serialize(), buf_clone);
        }
        
        {
            let data = b"123";
            let header = (data.len() as u32, 0x1, 0, 1);
            let buf = {
                let mut buf = Vec::new();
                buf.extend(pack_header(&header).to_vec().into_iter());
                buf.extend(data[..2].to_vec().into_iter());
                buf
            };
            let buf_clone = buf.clone();

            let raw = RawFrame::from(buf);

            assert_eq!(raw.header(), header);
            assert_eq!(raw.payload(), b"12");
            assert_eq!(raw.serialize(), buf_clone);
        }
        
        {
            let header = (0, 0x1, 0, 1);
            let buf = {
                let mut buf = Vec::new();
                buf.extend(pack_header(&header)[..5].to_vec().into_iter());
                buf
            };
            let buf_clone = buf.clone();

            let raw = RawFrame::from(buf);

            assert_eq!(raw.serialize(), buf_clone);
        }
        
        {
            assert_eq!(RawFrame::from(vec![]).serialize(), &[]);
        }
    }

    #[test]
    fn test_from_slice() {
        let buf = &b""[..];
        let frame = RawFrame::from(buf);
        assert_eq!(frame.as_ref(), buf);
    }

    #[test]
    fn test_raw_frame_serialize() {
        let data = b"123";
        let header = (data.len() as u32, 0x1, 0, 1);
        let buf = {
            let mut buf = Vec::new();
            buf.extend(pack_header(&header).to_vec().into_iter());
            buf.extend(data.to_vec().into_iter());
            buf
        };
        let raw: RawFrame = buf.clone().into();

        assert_eq!(raw.serialize(), buf);
    }

    #[test]
    fn test_raw_frame_into_vec() {
        let data = b"123";
        let header = (data.len() as u32, 0x1, 0, 1);
        let buf = {
            let mut buf = Vec::new();
            buf.extend(pack_header(&header).to_vec().into_iter());
            buf.extend(data.to_vec().into_iter());
            buf
        };
        let raw: RawFrame = buf.clone().into();

        let serialized = raw.serialize();
        let vec: Vec<_> = raw.into();
        
        assert_eq!(vec, buf);
        
        assert_eq!(vec, serialized);
    }

    #[test]
    fn test_raw_frame_as_frame_ir() {
        let data = b"123";
        let header = (data.len() as u32, 0x1, 0, 1);
        let buf = {
            let mut buf = Vec::new();
            buf.extend(pack_header(&header).to_vec().into_iter());
            buf.extend(data.to_vec().into_iter());
            buf
        };
        let raw: RawFrame = buf.clone().into();

        let mut serialized = io::Cursor::new(Vec::new());
        raw.serialize_into(&mut serialized).unwrap();

        assert_eq!(serialized.into_inner(), buf);
    }

    #[test]
    fn test_raw_frame_len() {
        {
            
            let buf = b"123";
            let frame = RawFrame::from(&buf[..]);
            assert_eq!(buf.len(), frame.len());
        }
        {
            
            let buf = vec![0, 0, 1, 0, 0, 0, 0, 0, 0];
            let frame = RawFrame::from(&buf[..]);
            assert_eq!(buf.len(), frame.len());
        }
        {
            let buf = vec![0, 0, 1, 0, 0, 0, 0, 0, 0, 1];
            let frame = RawFrame::from(&buf[..]);
            assert_eq!(buf.len(), frame.len());
        }
    }
}
