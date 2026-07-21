
use std::io;

use http::{ErrorCode, StreamId};
use http::frame::{Frame, FrameIR, FrameBuilder, FrameHeader, RawFrame, NoFlag};

pub const RST_STREAM_FRAME_LEN: u32 = 4;

pub const RST_STREAM_FRAME_TYPE: u8 = 0x3;

#[derive(Clone, Debug, PartialEq)]
pub struct RstStreamFrame {
    raw_error_code: u32,
    stream_id: StreamId,
    flags: u8,
}

impl RstStreamFrame {
    
    pub fn new(stream_id: StreamId, error_code: ErrorCode) -> RstStreamFrame { panic!("STUB: not implemented") }

    pub fn with_raw_error_code(stream_id: StreamId, raw_error_code: u32) -> RstStreamFrame { panic!("STUB: not implemented") }

    pub fn error_code(&self) -> ErrorCode { panic!("STUB: not implemented") }

    pub fn raw_error_code(&self) -> u32 { panic!("STUB: not implemented") }
}

impl<'a> Frame<'a> for RstStreamFrame {
    type FlagType = NoFlag;

    fn from_raw(raw_frame: &'a RawFrame<'a>) -> Option<Self> { panic!("STUB: not implemented") }

    fn is_set(&self, _: NoFlag) -> bool { panic!("STUB: not implemented") }
    fn get_stream_id(&self) -> StreamId { panic!("STUB: not implemented") }
    fn get_header(&self) -> FrameHeader { panic!("STUB: not implemented") }
}

impl FrameIR for RstStreamFrame {
    fn serialize_into<B: FrameBuilder>(self, builder: &mut B) -> io::Result<()> { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::RstStreamFrame;

    use http::tests::common::serialize_frame;
    use http::ErrorCode;
    use http::frame::{pack_header, FrameHeader, Frame};

    fn prepare_frame_bytes(header: FrameHeader, payload: Vec<u8>) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend(pack_header(&header).to_vec());
        buf.extend(payload);
        buf
    }

    #[test]
    fn test_parse_valid() {
        let raw = prepare_frame_bytes((4, 0x3, 0, 1), vec![0, 0, 0, 1]);
        let rst = RstStreamFrame::from_raw(&raw.into()).expect("Valid frame expected");
        assert_eq!(rst.error_code(), ErrorCode::ProtocolError);
        assert_eq!(rst.get_stream_id(), 1);
    }

    #[test]
    fn test_parse_valid_with_unknown_flags() {
        let raw = prepare_frame_bytes((4, 0x3, 0x80, 1), vec![0, 0, 0, 1]);
        let rst = RstStreamFrame::from_raw(&raw.into()).expect("Valid frame expected");
        assert_eq!(rst.error_code(), ErrorCode::ProtocolError);
        assert_eq!(rst.get_stream_id(), 1);
        
        assert_eq!(rst.get_header().2, 0x80);
    }

    #[test]
    fn test_parse_unknown_error_code() {
        let raw = prepare_frame_bytes((4, 0x3, 0x80, 1), vec![1, 0, 0, 1]);
        let rst = RstStreamFrame::from_raw(&raw.into()).expect("Valid frame expected");
        
        assert_eq!(rst.error_code(), ErrorCode::InternalError);
        
        assert_eq!(rst.raw_error_code(), 0x01000001);
    }

    #[test]
    fn test_parse_invalid_stream_id() {
        let raw = prepare_frame_bytes((4, 0x3, 0x80, 0), vec![0, 0, 0, 1]);
        assert!(RstStreamFrame::from_raw(&raw.into()).is_none());
    }

    #[test]
    fn test_parse_invalid_payload_size() {
        let raw = prepare_frame_bytes((5, 0x3, 0x00, 2), vec![0, 0, 0, 1, 0]);
        assert!(RstStreamFrame::from_raw(&raw.into()).is_none());
    }

    #[test]
    fn test_parse_invalid_id() {
        let raw = prepare_frame_bytes((4, 0x1, 0x00, 2), vec![0, 0, 0, 1, 0]);
        assert!(RstStreamFrame::from_raw(&raw.into()).is_none());
    }

    #[test]
    fn test_serialize_protocol_error() {
        let frame = RstStreamFrame::new(1, ErrorCode::ProtocolError);
        let raw = serialize_frame(&frame);
        assert_eq!(raw, prepare_frame_bytes((4, 0x3, 0, 1), vec![0, 0, 0, 1]));
    }

    #[test]
    fn test_serialize_stream_closed() {
        let frame = RstStreamFrame::new(2, ErrorCode::StreamClosed);
        let raw = serialize_frame(&frame);
        assert_eq!(raw, prepare_frame_bytes((4, 0x3, 0, 2), vec![0, 0, 0, 0x5]));
    }

    #[test]
    fn test_serialize_raw_error_code() {
        let frame = RstStreamFrame::with_raw_error_code(3, 1024);
        let raw = serialize_frame(&frame);
        assert_eq!(raw,
                   prepare_frame_bytes((4, 0x3, 0, 3), vec![0, 0, 0x04, 0]));
    }

    #[test]
    fn test_partial_eq() {
        let frame1 = RstStreamFrame::with_raw_error_code(3, 1);
        let frame2 = RstStreamFrame::new(3, ErrorCode::ProtocolError);
        assert_eq!(frame1, frame2);
    }
}
