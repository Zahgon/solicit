
use std::io;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::net::Shutdown;

use http::HttpResult;
use http::frame::{FrameIR, RawFrame, unpack_header};
use http::connection::{SendFrame, ReceiveFrame, HttpFrame};

pub trait TransportStream: Read + Write + Sized {
    
    fn read_exact(&mut self, buf: &mut [u8]) -> io::Result<()> { panic!("STUB: not implemented") }

    fn try_split(&self) -> Result<Self, io::Error>;

    fn close(&mut self) -> Result<(), io::Error>;
}

impl TransportStream for TcpStream {
    fn try_split(&self) -> Result<TcpStream, io::Error> { panic!("STUB: not implemented") }

    fn close(&mut self) -> Result<(), io::Error> { panic!("STUB: not implemented") }
}

impl<T> SendFrame for T
    where T: TransportStream
{
    fn send_frame<F: FrameIR>(&mut self, frame: F) -> HttpResult<()> { panic!("STUB: not implemented") }
}

pub struct TransportReceiveFrame<'a, TS>
    where TS: TransportStream + 'a
{
    ts: &'a mut TS,
    raw_frame: Option<RawFrame<'a>>,
}

impl<'a, TS> TransportReceiveFrame<'a, TS>
    where TS: TransportStream
{
    
    pub fn new(ts: &'a mut TS) -> TransportReceiveFrame<'a, TS> { panic!("STUB: not implemented") }
}

impl<'a, TS> ReceiveFrame for TransportReceiveFrame<'a, TS>
    where TS: TransportStream
{
    fn recv_frame(&mut self) -> HttpResult<HttpFrame> { panic!("STUB: not implemented") }
}

#[cfg(feature="tls")]
use openssl::ssl::SslStream;
#[cfg(feature="tls")]
impl TransportStream for SslStream<TcpStream> {
    fn try_split(&self) -> Result<SslStream<TcpStream>, io::Error> { panic!("STUB: not implemented") }

    fn close(&mut self) -> Result<(), io::Error> { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::{TransportStream, TransportReceiveFrame};

    use http::tests::common::{serialize_frame, build_stub_from_frames, StubTransportStream};
    use http::HttpError;
    use http::connection::{HttpFrame, SendFrame, ReceiveFrame};
    use http::frame::{RawFrame, DataFrame, HeadersFrame, pack_header};

    fn send_frame<S: SendFrame>(sender: &mut S, frame: HttpFrame) -> Vec<u8> {
        match frame {
            HttpFrame::DataFrame(frame) => {
                let ret = serialize_frame(&frame);
                sender.send_frame(frame).unwrap();
                ret
            }
            HttpFrame::HeadersFrame(frame) => {
                let ret = serialize_frame(&frame);
                sender.send_frame(frame).unwrap();
                ret
            }
            HttpFrame::RstStreamFrame(frame) => {
                let ret = serialize_frame(&frame);
                sender.send_frame(frame).unwrap();
                ret
            }
            HttpFrame::SettingsFrame(frame) => {
                let ret = serialize_frame(&frame);
                sender.send_frame(frame).unwrap();
                ret
            },
            HttpFrame::PingFrame(frame) => {
                let ret = serialize_frame(&frame);
                sender.send_frame(frame).unwrap();
                ret
            },
            HttpFrame::GoawayFrame(frame) => {
                let ret = serialize_frame(&frame);
                sender.send_frame(frame).unwrap();
                ret
            }
            HttpFrame::WindowUpdateFrame(frame) => {
                let ret = serialize_frame(&frame);
                sender.send_frame(frame).unwrap();
                ret
            }
            HttpFrame::UnknownFrame(frame) => {
                let ret = serialize_frame(&frame);
                let raw: RawFrame = frame.into();
                sender.send_frame(raw).unwrap();
                ret
            }
        }
    }

    #[test]
    fn test_send_frame_for_transport_stream_individual() {
        let frames: Vec<HttpFrame> = vec![
            HttpFrame::HeadersFrame(HeadersFrame::new(vec![], 1)),
            HttpFrame::DataFrame(DataFrame::new(1)),
            HttpFrame::DataFrame(DataFrame::new(3)),
            HttpFrame::HeadersFrame(HeadersFrame::new(vec![], 3)),
            HttpFrame::UnknownFrame(From::from(RawFrame::from(vec![0; 9]))),
        ];
        for frame in frames.into_iter() {
            let mut stream = StubTransportStream::with_stub_content(&[]);
            let frame_serialized = send_frame(&mut stream, frame);
            assert_eq!(stream.get_written(), frame_serialized);
        }
    }

    #[test]
    fn test_send_frame_for_transport_stream() {
        let frames: Vec<HttpFrame> = vec![
            HttpFrame::HeadersFrame(HeadersFrame::new(vec![], 1)),
            HttpFrame::DataFrame(DataFrame::new(1)),
            HttpFrame::DataFrame(DataFrame::new(3)),
            HttpFrame::HeadersFrame(HeadersFrame::new(vec![], 3)),
            HttpFrame::UnknownFrame(From::from(RawFrame::from(vec![0; 9]))),
        ];
        let mut stream = StubTransportStream::with_stub_content(&[]);
        let mut previous = 0;
        for frame in frames.into_iter() {
            let frame_serialized = send_frame(&mut stream, frame);
            let written = stream.get_written();
            assert_eq!(&written[previous..], &frame_serialized[..]);
            previous = written.len();
        }
    }

    #[test]
    fn test_send_frame_closed_stream() {
        let mut stream = StubTransportStream::with_stub_content(&vec![]);
        stream.close().unwrap();

        let res = stream.send_frame(HeadersFrame::new(vec![], 1));

        assert!(res.is_err());
    }

    #[test]
    fn test_recv_frame_for_transport_stream() {
        let unknown_frame = RawFrame::from({
            let mut buf: Vec<u8> = Vec::new();
            
            let header = (1u32, 10u8, 0u8, 1u32);
            buf.extend(pack_header(&header).to_vec().into_iter());
            buf.push(1);
            buf
        });
        let frames: Vec<HttpFrame> = vec![
            HttpFrame::HeadersFrame(HeadersFrame::new(vec![], 1)),
            HttpFrame::DataFrame(DataFrame::new(1)),
            HttpFrame::DataFrame(DataFrame::new(3)),
            HttpFrame::HeadersFrame(HeadersFrame::new(vec![], 3)),
            HttpFrame::UnknownFrame(From::from(unknown_frame)),
        ];
        let mut stream = StubTransportStream::with_stub_content(&build_stub_from_frames(&frames));

        fn assert_equal<'a>(orig: HttpFrame<'a>, next: HttpFrame<'a>) {
            assert_eq!(orig, next);
        }
        let mut receiver = TransportReceiveFrame::new(&mut stream);
        for frame in frames.into_iter() {
            assert_equal(frame, receiver.recv_frame().unwrap());
        }
        
        assert!(receiver.recv_frame().is_err());
    }

    #[test]
    fn test_recv_frame_for_transport_stream_incomplete_frame() {
        let frame = DataFrame::with_data(1, vec![1, 2, 3]);
        let serialized: Vec<u8> = serialize_frame(&frame);

        {
            
            let mut stream = StubTransportStream::with_stub_content(&serialized[..5]);
            let mut receiver = TransportReceiveFrame::new(&mut stream);

            assert!(receiver.recv_frame().is_err());
        }
        {
            
            let mut stream = StubTransportStream::with_stub_content(&serialized[..10]);
            let mut receiver = TransportReceiveFrame::new(&mut stream);

            assert!(receiver.recv_frame().is_err());
        }
    }

    #[test]
    fn test_recv_frame_invalid() {
        
        let serialized = serialize_frame(&HeadersFrame::new(vec![], 0));
        let mut stream = StubTransportStream::with_stub_content(&serialized);
        let mut receiver = TransportReceiveFrame::new(&mut stream);

        assert_eq!(receiver.recv_frame().err().unwrap(),
                   HttpError::InvalidFrame);
    }

}
