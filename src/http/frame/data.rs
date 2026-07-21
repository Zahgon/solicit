
use std::io;
use std::borrow::Cow;
use http::StreamId;
use http::frame::{FrameBuilder, FrameIR, Flag, Frame, FrameHeader, RawFrame, parse_padded_payload};

#[derive(Clone)]
#[derive(PartialEq)]
#[derive(Debug)]
#[derive(Copy)]
pub enum DataFlag {
    EndStream = 0x1,
    Padded = 0x8,
}

impl Flag for DataFlag {
    #[inline]
    fn bitmask(&self) -> u8 { panic!("STUB: not implemented") }
}

pub struct DataChunk<'a>(Cow<'a, [u8]>);
impl<'a> From<Vec<u8>> for DataChunk<'a> {
    fn from(vec: Vec<u8>) -> DataChunk<'a> { panic!("STUB: not implemented") }
}
impl<'a> From<&'a [u8]> for DataChunk<'a> {
    fn from(buf: &'a [u8]) -> DataChunk<'a> { panic!("STUB: not implemented") }
}

#[derive(PartialEq)]
#[derive(Debug)]
#[derive(Clone)]
pub struct DataFrame<'a> {
    
    pub data: Cow<'a, [u8]>,
    
    flags: u8,
    
    stream_id: StreamId,
    
    padding_len: Option<u8>,
}

impl<'a> DataFrame<'a> {
    
    pub fn new(stream_id: StreamId) -> DataFrame<'a> { panic!("STUB: not implemented") }

    pub fn with_data<D: Into<DataChunk<'a>>>(stream_id: StreamId, data: D) -> DataFrame<'a> { panic!("STUB: not implemented") }

    pub fn is_padded(&self) -> bool { panic!("STUB: not implemented") }

    pub fn is_end_of_stream(&self) -> bool { panic!("STUB: not implemented") }

    pub fn set_padding(&mut self, pad_len: u8) { panic!("STUB: not implemented") }

    pub fn payload_len(&self) -> u32 { panic!("STUB: not implemented") }

    fn parse_payload(payload: &[u8], padded: bool) -> Option<(&[u8], Option<u8>)> { panic!("STUB: not implemented") }

    pub fn set_flag(&mut self, flag: DataFlag) { panic!("STUB: not implemented") }
}

impl<'a> Frame<'a> for DataFrame<'a> {
    type FlagType = DataFlag;

    fn from_raw(raw_frame: &'a RawFrame<'a>) -> Option<DataFrame<'a>> { panic!("STUB: not implemented") }

    fn is_set(&self, flag: DataFlag) -> bool { panic!("STUB: not implemented") }

    fn get_stream_id(&self) -> StreamId { panic!("STUB: not implemented") }

    fn get_header(&self) -> FrameHeader { panic!("STUB: not implemented") }
}

impl<'a> FrameIR for DataFrame<'a> {
    fn serialize_into<B: FrameBuilder>(self, b: &mut B) -> io::Result<()> { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::{DataFlag, DataFrame};
    use http::frame::tests::build_padded_frame_payload;
    use http::tests::common::{raw_frame_from_parts, serialize_frame};
    use http::frame::{pack_header, Frame};

    #[test]
    fn test_data_frame_parse_no_padding() {
        let data = b"asdf";
        let payload = data.to_vec();
        
        let header = (payload.len() as u32, 0u8, 0u8, 1u32);

        let raw = raw_frame_from_parts(header.clone(), payload.to_vec());
        let frame: DataFrame = Frame::from_raw(&raw).unwrap();

        assert_eq!(&frame.data[..], &data[..]);
        
        assert_eq!(frame.get_header(), header);
    }

    #[test]
    fn test_data_frame_is_end_of_stream() {
        let mut frame = DataFrame::new(1);
        assert!(!frame.is_end_of_stream());
        frame.set_flag(DataFlag::EndStream);
        assert!(frame.is_end_of_stream());
    }

    #[test]
    fn test_data_frame_padded() {
        let data = b"asdf";
        let payload = build_padded_frame_payload(data, 5);
        
        let header = (payload.len() as u32, 0u8, 8u8, 1u32);

        let raw = raw_frame_from_parts(header.clone(), payload.to_vec());
        let frame: DataFrame = Frame::from_raw(&raw).unwrap();

        assert_eq!(&frame.data[..], &data[..]);
        
        assert_eq!(frame.get_header(), header);
    }

    #[test]
    fn test_data_frame_zero_len_payload() {
        let data = b"";
        let payload = data.to_vec();
        
        let header = (payload.len() as u32, 0u8, 0u8, 1u32);

        let raw = raw_frame_from_parts(header.clone(), payload.to_vec());
        let frame: DataFrame = Frame::from_raw(&raw).unwrap();

        assert_eq!(&frame.data[..], &data[..]);
        
        assert_eq!(frame.get_header(), header);
    }

    #[test]
    fn test_data_frame_padding_invalid() {
        let payload = vec![5, b'a', b's', b'd', b'f'];
        
        let header = (payload.len() as u32, 0u8, 8u8, 1u32);

        let raw = raw_frame_from_parts(header, payload);
        let frame: Option<DataFrame> = Frame::from_raw(&raw);

        assert!(frame.is_none())
    }

    #[test]
    fn test_data_frame_stream_zero() {
        let data = b"asdf";
        let payload = data.to_vec();
        
        let header = (payload.len() as u32, 0u8, 0u8, 0u32);

        let raw = raw_frame_from_parts(header, payload.to_vec());
        let frame: Option<DataFrame> = Frame::from_raw(&raw);

        assert!(frame.is_none());
    }

    #[test]
    fn test_data_frame_no_padding_empty() {
        let payload = [];
        let header = (payload.len() as u32, 0u8, 0u8, 1u32);

        let raw = raw_frame_from_parts(header.clone(), payload.to_vec());
        let frame: DataFrame = Frame::from_raw(&raw).unwrap();

        assert_eq!(&frame.data[..], &[][..]);
        
        assert_eq!(frame.get_header(), header);
    }

    #[test]
    fn test_data_frame_padding_empty_payload() {
        let payload = vec![];
        let header = (payload.len() as u32, 0u8, 8u8, 1u32);

        let raw = raw_frame_from_parts(header, payload);
        let frame: Option<DataFrame> = Frame::from_raw(&raw);

        assert!(frame.is_none());
    }

    #[test]
    fn test_data_frame_null_padding() {
        let data = b"test string";
        let payload = build_padded_frame_payload(data, 0);
        
        let header = (payload.len() as u32, 0u8, 8u8, 1u32);

        let raw = raw_frame_from_parts(header.clone(), payload.to_vec());
        let frame: DataFrame = Frame::from_raw(&raw).unwrap();

        assert_eq!(&frame.data[..], &data[..]);
        
        assert_eq!(frame.get_header(), header);
    }

    #[test]
    fn test_data_frame_invalid_type() {
        let data = b"dummy";
        let payload = build_padded_frame_payload(data, 0);
        
        let header = (payload.len() as u32, 1u8, 8u8, 1u32);

        let raw = raw_frame_from_parts(header, payload);
        let frame: Option<DataFrame> = Frame::from_raw(&raw);

        assert!(frame.is_none());
    }

    #[test]
    fn test_data_frame_serialize_no_padding_empty() {
        let frame = DataFrame::new(1);
        let expected = {
            let headers = pack_header(&(0, 0, 0, 1));
            let mut res: Vec<u8> = Vec::new();
            res.extend(headers.to_vec());

            res
        };

        let serialized = serialize_frame(&frame);

        assert_eq!(serialized, expected);
    }

    #[test]
    fn test_data_frame_serialize_no_padding() {
        let data = vec![1, 2, 3, 4, 5, 100];
        let frame = DataFrame::with_data(1, &data[..]);
        let expected = {
            let headers = pack_header(&(6, 0, 0, 1));
            let mut res: Vec<u8> = Vec::new();
            res.extend(headers.to_vec());
            res.extend(data.clone());

            res
        };

        let serialized = serialize_frame(&frame);

        assert_eq!(serialized, expected);
    }

    #[test]
    fn test_data_frame_serialize_padding() {
        let data = vec![1, 2, 3, 4, 5, 100];
        let mut frame = DataFrame::with_data(1, &data[..]);
        frame.set_padding(5);
        let expected = {
            let headers = pack_header(&(6 + 1 + 5, 0, 8, 1));
            let mut res: Vec<u8> = Vec::new();
            
            res.extend(headers.to_vec());
            
            res.push(5);
            
            res.extend(data.clone());
            
            for _ in 0..5 {
                res.push(0);
            }

            res
        };

        let serialized = serialize_frame(&frame);

        assert_eq!(serialized, expected);
    }

    #[test]
    fn test_data_frame_serialize_null_padding() {
        let data = vec![1, 2, 3, 4, 5, 100];
        let cloned = data.clone();
        let mut frame = DataFrame::with_data(1, data);
        frame.set_flag(DataFlag::Padded);
        let expected = {
            let headers = pack_header(&(6 + 1, 0, 8, 1));
            let mut res: Vec<u8> = Vec::new();
            
            res.extend(headers.to_vec());
            
            res.push(0);
            
            res.extend(cloned);

            res
        };

        let serialized = serialize_frame(&frame);

        assert_eq!(serialized, expected);
    }
}
