
use std::io;
use std::fmt;
use std::borrow::Cow;
use std::borrow::Borrow;
use std::convert::From;
use std::error::Error;

use hpack::decoder::DecoderError;

pub mod frame;
pub mod transport;
pub mod connection;
pub mod session;
pub mod priority;

pub mod client;
pub mod server;

pub const INITIAL_CONNECTION_WINDOW_SIZE: i32 = 65_535;

pub type StreamId = u32;

pub type OwnedHeader = (Vec<u8>, Vec<u8>);

pub struct HeaderPart<'a>(Cow<'a, [u8]>);

impl<'a> fmt::Debug for HeaderPart<'a> {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> Result<(), fmt::Error> { panic!("STUB: not implemented") }
}

impl<'a> From<Vec<u8>> for HeaderPart<'a> {
    fn from(vec: Vec<u8>) -> HeaderPart<'a> { panic!("STUB: not implemented") }
}

impl<'a> From<&'a [u8]> for HeaderPart<'a> {
    fn from(buf: &'a [u8]) -> HeaderPart<'a> { panic!("STUB: not implemented") }
}

impl<'a> From<Cow<'a, [u8]>> for HeaderPart<'a> {
    fn from(cow: Cow<'a, [u8]>) -> HeaderPart<'a> { panic!("STUB: not implemented") }
}

macro_rules! from_static_size_array {
    ($N:expr) => (
        impl<'a> From<&'a [u8; $N]> for HeaderPart<'a> {
            fn from(buf: &'a [u8; $N]) -> HeaderPart<'a> {
                buf[..].into()
            }
        }
    );
}

macro_rules! impl_from_static_size_array {
    ($($N:expr,)+) => {
        $(
            from_static_size_array!($N);
        )+
    }
}

impl_from_static_size_array!(
    0,
    1,
    2,
    3,
    4,
    5,
    6,
    7,
    8,
    9,
    10,
);

impl<'n, 'v> PartialEq<Header<'n, 'v>> for OwnedHeader {
    fn eq(&self, other: &Header<'n, 'v>) -> bool { panic!("STUB: not implemented") }
}

impl<'n, 'v> PartialEq<OwnedHeader> for Header<'n, 'v> {
    fn eq(&self, other: &OwnedHeader) -> bool { panic!("STUB: not implemented") }
}

#[derive(Clone, PartialEq)]
pub struct Header<'n, 'v> {
    name: Cow<'n, [u8]>,
    value: Cow<'v, [u8]>,
}

pub type StaticHeader = Header<'static, 'static>;

impl<'n, 'v> Header<'n, 'v> {
    
    pub fn new<N: Into<HeaderPart<'n>>, V: Into<HeaderPart<'v>>>(name: N,
                                                                 value: V)
                                                                 -> Header<'n, 'v> { panic!("STUB: not implemented") }

    pub fn name(&self) -> &[u8] { panic!("STUB: not implemented") }
    
    pub fn value(&self) -> &[u8] { panic!("STUB: not implemented") }
}

impl<'n, 'v> fmt::Debug for Header<'n, 'v> {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> Result<(), fmt::Error> { panic!("STUB: not implemented") }
}

impl<'n, 'v> Into<OwnedHeader> for Header<'n, 'v> {
    fn into(self) -> OwnedHeader { panic!("STUB: not implemented") }
}

impl<'n, 'v> Into<Header<'n, 'v>> for OwnedHeader {
    fn into(self) -> Header<'n, 'v> { panic!("STUB: not implemented") }
}

pub const ALPN_PROTOCOLS: &'static [&'static [u8]] = &[b"h2", b"h2-16", b"h2-15", b"h2-14"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ErrorCode {
    
    NoError = 0x0,
    
    ProtocolError = 0x1,
    
    InternalError = 0x2,
    
    FlowControlError = 0x3,
    
    SettingsTimeout = 0x4,
    
    StreamClosed = 0x5,
    
    FrameSizeError = 0x6,
    
    RefusedStream = 0x7,
    
    Cancel = 0x8,
    
    CompressionError = 0x9,
    
    ConnectError = 0xa,
    
    EnhanceYourCalm = 0xb,
    
    InadequateSecurity = 0xc,
    
    Http11Required = 0xd,
}

impl From<u32> for ErrorCode {
    
    fn from(code: u32) -> ErrorCode { panic!("STUB: not implemented") }
}

impl AsRef<str> for ErrorCode {
    fn as_ref(&self) -> &str { panic!("STUB: not implemented") }
}

impl Into<u32> for ErrorCode {
    #[inline]
    fn into(self) -> u32 { panic!("STUB: not implemented") }
}

#[derive(Debug, PartialEq, Clone)]
pub struct ConnectionError {
    error_code: ErrorCode,
    debug_data: Option<Vec<u8>>,
}

impl ConnectionError {
    
    pub fn new(error_code: ErrorCode) -> ConnectionError { panic!("STUB: not implemented") }
    
    pub fn with_debug_data(error_code: ErrorCode, debug_data: Vec<u8>) -> ConnectionError { panic!("STUB: not implemented") }

    pub fn error_code(&self) -> ErrorCode { panic!("STUB: not implemented") }
    
    pub fn debug_data(&self) -> Option<&[u8]> { panic!("STUB: not implemented") }
    
    pub fn debug_str(&self) -> Option<&str> { panic!("STUB: not implemented") }
}

impl fmt::Display for ConnectionError {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl Error for ConnectionError {
    fn description(&self) -> &str { panic!("STUB: not implemented") }
}

#[derive(Debug)]
pub enum HttpError {
    
    IoError(io::Error),
    
    InvalidFrame,
    
    PeerConnectionError(ConnectionError),
    
    CompressionError(DecoderError),
    
    WindowSizeOverflow,
    UnknownStreamId,
    UnableToConnect,
    MalformedResponse,
    Other(Box<Error + Send + Sync>),
}

impl From<io::Error> for HttpError {
    fn from(err: io::Error) -> HttpError { panic!("STUB: not implemented") }
}

impl fmt::Display for HttpError {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl Error for HttpError {
    fn description(&self) -> &str { panic!("STUB: not implemented") }

    fn cause(&self) -> Option<&Error> { panic!("STUB: not implemented") }
}

#[cfg(test)]
impl PartialEq for HttpError {
    fn eq(&self, other: &HttpError) -> bool { panic!("STUB: not implemented") }
}

pub type HttpResult<T> = Result<T, HttpError>;

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct WindowSize(i32);
impl WindowSize {
    
    pub fn try_increase(&mut self, delta: u32) -> Result<(), ()> { panic!("STUB: not implemented") }

    pub fn try_decrease(&mut self, delta: i32) -> Result<(), ()> { panic!("STUB: not implemented") }

    pub fn new(size: i32) -> WindowSize { panic!("STUB: not implemented") }
    
    pub fn size(&self) -> i32 { panic!("STUB: not implemented") }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum HttpScheme {
    
    Http,
    
    Https,
}

impl HttpScheme {
    
    #[inline]
    pub fn as_bytes(&self) -> &'static [u8] { panic!("STUB: not implemented") }
}

#[derive(Clone)]
pub struct Response<'n, 'v> {
    
    pub stream_id: StreamId,
    
    pub headers: Vec<Header<'n, 'v>>,
    
    pub body: Vec<u8>,
}

pub type StaticResponse = Response<'static, 'static>;

impl<'n, 'v> Response<'n, 'v> {
    
    pub fn new(stream_id: StreamId, headers: Vec<OwnedHeader>, body: Vec<u8>) -> Response<'n, 'v> { panic!("STUB: not implemented") }

    pub fn status_code(&self) -> HttpResult<u16> { panic!("STUB: not implemented") }

    fn parse_status_code(buf: &[u8]) -> HttpResult<u16> { panic!("STUB: not implemented") }
}

#[derive(Clone)]
pub struct Request<'n, 'v> {
    pub stream_id: u32,
    pub headers: Vec<Header<'n, 'v>>,
    pub body: Vec<u8>,
}

#[cfg(test)]
pub mod tests;
