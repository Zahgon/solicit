
use std::io;

use http::StreamId;
use http::frame::{Frame, FrameIR, FrameBuilder, FrameHeader, RawFrame, NoFlag};

pub const WINDOW_UPDATE_FRAME_LEN: u32 = 4;

pub const WINDOW_UPDATE_FRAME_TYPE: u8 = 0x8;

#[derive(Clone, Debug, PartialEq)]
pub struct WindowUpdateFrame {
    stream_id: StreamId,
    increment: u32,
    flags: u8,
}

impl WindowUpdateFrame {
    
    pub fn for_connection(increment: u32) -> WindowUpdateFrame { panic!("STUB: not implemented") }

    pub fn for_stream(stream_id: StreamId, increment: u32) -> WindowUpdateFrame { panic!("STUB: not implemented") }

    pub fn increment(&self) -> u32 { panic!("STUB: not implemented") }
}

impl<'a> Frame<'a> for WindowUpdateFrame {
    type FlagType = NoFlag;

    fn from_raw(raw_frame: &'a RawFrame<'a>) -> Option<Self> { panic!("STUB: not implemented") }

    fn is_set(&self, _: NoFlag) -> bool { panic!("STUB: not implemented") }
    fn get_stream_id(&self) -> StreamId { panic!("STUB: not implemented") }
    fn get_header(&self) -> FrameHeader { panic!("STUB: not implemented") }
}

impl FrameIR for WindowUpdateFrame {
    fn serialize_into<B: FrameBuilder>(self, builder: &mut B) -> io::Result<()> { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::WindowUpdateFrame;

    use http::tests::common::{serialize_frame, raw_frame_from_parts};
    use http::frame::Frame;

    #[test]
    fn test_parse_valid_connection_level() {
        let raw = raw_frame_from_parts((4, 0x8, 0, 0), vec![0, 0, 0, 1]);
        let frame = WindowUpdateFrame::from_raw(&raw).expect("expected valid WINDOW_UPDATE");
        assert_eq!(frame.increment(), 1);
        assert_eq!(frame.get_stream_id(), 0);
    }

    #[test]
    fn test_parse_valid_max_increment() {
        let raw = raw_frame_from_parts((4, 0x8, 0, 0), vec![0xff, 0xff, 0xff, 0xff]);
        let frame = WindowUpdateFrame::from_raw(&raw).expect("valid WINDOW_UPDATE");
        
        assert_eq!(frame.increment(), 0x7FFFFFFF);
    }

    #[test]
    fn test_parse_valid_stream_level() {
        let raw = raw_frame_from_parts((4, 0x8, 0, 1), vec![0, 0, 0, 1]);
        let frame = WindowUpdateFrame::from_raw(&raw).expect("expected valid WINDOW_UPDATE");
        assert_eq!(frame.increment(), 1);
        assert_eq!(frame.get_stream_id(), 1);
    }

    #[test]
    fn test_parse_increment_zero() {
        let raw = raw_frame_from_parts((4, 0x8, 0, 1), vec![0, 0, 0, 0]);
        let frame = WindowUpdateFrame::from_raw(&raw).expect("expected valid WINDOW_UPDATE");
        assert_eq!(frame.increment(), 0);
        assert_eq!(frame.get_stream_id(), 1);
    }

    #[test]
    fn test_serialize_connection_level() {
        let frame = WindowUpdateFrame::for_connection(10);
        let expected: Vec<u8> = raw_frame_from_parts((4, 0x8, 0, 0), vec![0, 0, 0, 10]).into();
        let serialized = serialize_frame(&frame);

        assert_eq!(expected, serialized);
    }

    #[test]
    fn test_serialize_stream_level() {
        let frame = WindowUpdateFrame::for_stream(1, 10);
        let expected: Vec<u8> = raw_frame_from_parts((4, 0x8, 0, 1), vec![0, 0, 0, 10]).into();
        let serialized = serialize_frame(&frame);

        assert_eq!(expected, serialized);
    }
}
