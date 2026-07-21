
use std::convert::AsRef;
use std::net::TcpStream;
use std::path::Path;
use std::error;
use std::fmt;
use std::str;
use std::io;
use http::{HttpScheme, ALPN_PROTOCOLS};

use super::{ClientStream, write_preface, HttpConnect, HttpConnectError};

use openssl::ssl::{Ssl, SslStream, SslContext};
use openssl::ssl::{SSL_VERIFY_PEER, SSL_VERIFY_FAIL_IF_NO_PEER_CERT};
use openssl::ssl::SSL_OP_NO_COMPRESSION;
use openssl::ssl::error::SslError;
use openssl::ssl::SslMethod;

pub struct TlsConnector<'a, 'ctx> {
    pub host: &'a str,
    context: Http2TlsContext<'ctx>,
}

enum Http2TlsContext<'a> {
    
    Wrapped(&'a SslContext),
    
    CertPath(&'a Path),
}

pub enum TlsConnectError {
    
    IoError(io::Error),
    
    SslError(SslError),
    
    Http2NotSupported(SslStream<TcpStream>),
}

impl fmt::Debug for TlsConnectError {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl fmt::Display for TlsConnectError {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl error::Error for TlsConnectError {
    fn description(&self) -> &str { panic!("STUB: not implemented") }

    fn cause(&self) -> Option<&error::Error> { panic!("STUB: not implemented") }
}

impl From<io::Error> for TlsConnectError {
    fn from(err: io::Error) -> TlsConnectError { panic!("STUB: not implemented") }
}

impl From<SslError> for TlsConnectError {
    fn from(err: SslError) -> TlsConnectError { panic!("STUB: not implemented") }
}

impl HttpConnectError for TlsConnectError {}

impl<'a, 'ctx> TlsConnector<'a, 'ctx> {
    
    pub fn new<P: AsRef<Path>>(host: &'a str, ca_file_path: &'ctx P) -> TlsConnector<'a, 'ctx> { panic!("STUB: not implemented") }

    pub fn with_context(host: &'a str, context: &'ctx SslContext) -> TlsConnector<'a, 'ctx> { panic!("STUB: not implemented") }

    pub fn build_default_context(ca_file_path: &Path) -> Result<SslContext, TlsConnectError> { panic!("STUB: not implemented") }
}

impl<'a, 'ctx> HttpConnect for TlsConnector<'a, 'ctx> {
    type Stream = SslStream<TcpStream>;
    type Err = TlsConnectError;

    fn connect(self) -> Result<ClientStream<SslStream<TcpStream>>, TlsConnectError> { panic!("STUB: not implemented") }
}
