
use std::io;

use http::StreamId;
use http::frame::{
    Frame,
    FrameIR,
    FrameBuilder,
    FrameHeader,
    RawFrame,
    Flag,
};

pub const PING_FRAME_LEN: u32 = 8;

pub const PING_FRAME_TYPE: u8 = 0x6;

pub struct PingFlag;
impl Flag for PingFlag {
    fn bitmask(&self) -> u8 { panic!("STUB: not implemented") }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PingFrame {
    opaque_data: u64,
    flags: u8,
}

impl PingFrame {
    
    pub fn new() -> Self { panic!("STUB: not implemented") }

    pub fn new_ack(opaque_data: u64) -> Self { panic!("STUB: not implemented") }

    pub fn with_data(opaque_data: u64) -> Self { panic!("STUB: not implemented") }

    pub fn is_ack(&self) -> bool { panic!("STUB: not implemented") }

    pub fn opaque_data(&self) -> u64 { panic!("STUB: not implemented") }
}

impl<'a> Frame<'a> for PingFrame {
    type FlagType = PingFlag;

    fn from_raw(raw_frame: &'a RawFrame<'a>) -> Option<Self> { panic!("STUB: not implemented") }

    fn is_set(&self, flag: PingFlag) -> bool { panic!("STUB: not implemented") }

    fn get_stream_id(&self) -> StreamId { panic!("STUB: not implemented") }

    fn get_header(&self) -> FrameHeader { panic!("STUB: not implemented") }
}

impl<'a> FrameIR for PingFrame {
    fn serialize_into<B: FrameBuilder>(self, builder: &mut B) -> io::Result<()> { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::PingFrame;

    use http::tests::common::{serialize_frame, raw_frame_from_parts};
    use http::frame::Frame;

    #[test]
    fn test_parse_not_ack() {
        let raw = raw_frame_from_parts((8, 0x6, 0, 0), vec![0, 0, 0, 0, 0, 0, 0, 0]);
        let frame = PingFrame::from_raw(&raw).expect("Expected successful parse");
        assert_eq!(frame.is_ack(), false);
        assert_eq!(frame.opaque_data(), 0);
    }

    #[test]
    fn test_parse_ack() {
        let raw = raw_frame_from_parts((8, 0x6, 1, 0), vec![0, 0, 0, 0, 0, 0, 0, 0]);
        let frame = PingFrame::from_raw(&raw).expect("Expected successful parse");
        assert_eq!(frame.is_ack(), true);
        assert_eq!(frame.opaque_data(), 0);
    }

    #[test]
    fn test_parse_opaque_data() {
        let raw = raw_frame_from_parts((8, 0x6, 1, 0), vec![1, 2, 3, 4, 5, 6, 7, 8]);
        let frame = PingFrame::from_raw(&raw).expect("Expected successful parse");
        assert_eq!(frame.is_ack(), true);
        assert_eq!(frame.opaque_data(), 0x0102030405060708);
    }

    #[test]
    fn test_serialize() {
        let frame = PingFrame::new_ack(0);
        let expected: Vec<u8> = raw_frame_from_parts(
            (8, 0x6, 1, 0),
            vec![0, 0, 0, 0, 0, 0, 0, 0]).into();

        let raw = serialize_frame(&frame);

        assert_eq!(expected, raw);
    }
}
