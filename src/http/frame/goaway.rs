
use std::io;

use http::{ErrorCode, StreamId};
use http::frame::{Frame, FrameIR, FrameBuilder, FrameHeader, RawFrame, NoFlag, parse_stream_id};

pub const GOAWAY_MIN_FRAME_LEN: u32 = 8;

pub const GOAWAY_FRAME_TYPE: u8 = 0x7;

#[derive(Clone, Debug, PartialEq)]
pub struct GoawayFrame<'a> {
    last_stream_id: StreamId,
    raw_error_code: u32,
    debug_data: Option<&'a [u8]>,
    flags: u8,
}

impl<'a> GoawayFrame<'a> {
    
    pub fn new(last_stream_id: StreamId, error_code: ErrorCode) -> Self { panic!("STUB: not implemented") }

    pub fn with_debug_data(last_stream_id: StreamId, raw_error: u32, debug_data: &'a [u8]) -> Self { panic!("STUB: not implemented") }

    pub fn error_code(&self) -> ErrorCode { panic!("STUB: not implemented") }

    pub fn raw_error_code(&self) -> u32 { panic!("STUB: not implemented") }

    pub fn last_stream_id(&self) -> StreamId { panic!("STUB: not implemented") }

    pub fn debug_data(&self) -> Option<&[u8]> { panic!("STUB: not implemented") }

    pub fn payload_len(&self) -> u32 { panic!("STUB: not implemented") }
}

impl<'a> Frame<'a> for GoawayFrame<'a> {
    type FlagType = NoFlag;

    fn from_raw(raw_frame: &'a RawFrame<'a>) -> Option<Self> { panic!("STUB: not implemented") }

    fn is_set(&self, _: NoFlag) -> bool { panic!("STUB: not implemented") }
    fn get_stream_id(&self) -> StreamId { panic!("STUB: not implemented") }
    fn get_header(&self) -> FrameHeader { panic!("STUB: not implemented") }
}

impl<'a> FrameIR for GoawayFrame<'a> {
    fn serialize_into<B: FrameBuilder>(self, builder: &mut B) -> io::Result<()> { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::GoawayFrame;

    use http::tests::common::{serialize_frame, raw_frame_from_parts};
    use http::ErrorCode;
    use http::frame::Frame;

    #[test]
    fn test_parse_valid_no_debug_data() {
        let raw = raw_frame_from_parts((8, 0x7, 0, 0), vec![0, 0, 0, 0, 0, 0, 0, 1]);
        let frame = GoawayFrame::from_raw(&raw).expect("Expected successful parse");
        assert_eq!(frame.error_code(), ErrorCode::ProtocolError);
        assert_eq!(frame.last_stream_id(), 0);
        assert_eq!(frame.debug_data(), None);
    }

    #[test]
    fn test_parse_valid_no_debug_data_2() {
        let raw = raw_frame_from_parts((8, 0x7, 0, 0), vec![0, 0, 1, 0, 0, 0, 0, 1]);
        let frame = GoawayFrame::from_raw(&raw).expect("Expected successful parse");
        assert_eq!(frame.error_code(), ErrorCode::ProtocolError);
        assert_eq!(frame.last_stream_id(), 0x00000100);
        assert_eq!(frame.debug_data(), None);
    }

    #[test]
    fn test_parse_valid_with_debug_data() {
        let raw = raw_frame_from_parts((12, 0x7, 0, 0), vec![0, 0, 0, 0, 0, 0, 0, 1, 1, 2, 3, 4]);
        let frame = GoawayFrame::from_raw(&raw).expect("Expected successful parse");
        assert_eq!(frame.error_code(), ErrorCode::ProtocolError);
        assert_eq!(frame.last_stream_id(), 0);
        assert_eq!(frame.debug_data(), Some(&[1, 2, 3, 4][..]));
    }

    #[test]
    fn test_parse_ignores_reserved_bit() {
        let raw = raw_frame_from_parts((8, 0x7, 0, 0), vec![0x80, 0, 0, 0, 0, 0, 0, 1]);
        let frame = GoawayFrame::from_raw(&raw).expect("Expected successful parse");
        assert_eq!(frame.error_code(), ErrorCode::ProtocolError);
        assert_eq!(frame.last_stream_id(), 0);
        assert_eq!(frame.debug_data(), None);
    }

    #[test]
    fn test_parse_invalid_id() {
        let raw = raw_frame_from_parts((12, 0x1, 0, 0), vec![0, 0, 0, 0, 0, 0, 0, 1, 1, 2, 3, 4]);
        assert!(GoawayFrame::from_raw(&raw).is_none(), "expected invalid id");
    }

    #[test]
    fn test_parse_invalid_stream_id() {
        let raw = raw_frame_from_parts((8, 0x7, 0, 3), vec![0, 0, 0, 0, 0, 0, 0, 1]);
        assert!(GoawayFrame::from_raw(&raw).is_none(),
                "expected invalid stream id");
    }

    #[test]
    fn test_parse_invalid_length() {
        
        let raw = raw_frame_from_parts((7, 0x1, 0, 0), vec![0, 0, 0, 0, 0, 0, 1]);
        assert!(GoawayFrame::from_raw(&raw).is_none(), "expected too short");
    }

    #[test]
    fn test_serialize_no_debug_data() {
        let frame = GoawayFrame::new(0, ErrorCode::ProtocolError);
        let expected: Vec<u8> = raw_frame_from_parts((8, 0x7, 0, 0), vec![0, 0, 0, 0, 0, 0, 0, 1])
                                    .into();
        let raw = serialize_frame(&frame);

        assert_eq!(expected, raw);
    }

    #[test]
    fn test_serialize_with_debug_data() {
        let frame = GoawayFrame::with_debug_data(0, ErrorCode::ProtocolError.into(), b"Hi!");
        let expected: Vec<u8> = raw_frame_from_parts((11, 0x7, 0, 0),
                                                     vec![0, 0, 0, 0, 0, 0, 0, 1, b'H', b'i',
                                                          b'!'])
                                    .into();
        let raw = serialize_frame(&frame);

        assert_eq!(expected, raw);
    }

    #[test]
    fn test_serialize_raw_error() {
        let frame = GoawayFrame::with_debug_data(1, 0x0001AA, &[]);
        let expected: Vec<u8> = raw_frame_from_parts((8, 0x7, 0, 0),
                                                     vec![0, 0, 0, 1, 0, 0, 0x1, 0xAA])
                                    .into();
        let raw = serialize_frame(&frame);

        assert_eq!(expected, raw);
    }
}
