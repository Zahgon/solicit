
use http::{StreamId, HttpResult, HttpError, Response, Header, HttpScheme};
use http::transport::{TransportStream, TransportReceiveFrame};
use http::connection::{HttpConnection, SendStatus};
use http::session::{SessionState, DefaultSessionState, DefaultStream, Stream};
use http::session::Client as ClientMarker;
use http::client::{ClientConnection, HttpConnect, RequestStream, ClientStream};

pub struct SimpleClient<S>
    where S: TransportStream
{
    
    conn: ClientConnection,
    
    host: Vec<u8>,
    
    receiver: S,
    
    sender: S,
}

impl<S> SimpleClient<S>
    where S: TransportStream
{
    
    pub fn with_stream(stream: S, host: String, scheme: HttpScheme) -> HttpResult<SimpleClient<S>> { panic!("STUB: not implemented") }

    pub fn with_connector<C>(connector: C) -> HttpResult<SimpleClient<S>>
        where C: HttpConnect<Stream = S>
    { panic!("STUB: not implemented") }

    #[inline]
    fn init(&mut self) -> HttpResult<()> { panic!("STUB: not implemented") }

    pub fn request(&mut self,
                   method: &[u8],
                   path: &[u8],
                   extras: &[Header],
                   body: Option<Vec<u8>>)
                   -> HttpResult<StreamId> { panic!("STUB: not implemented") }

    pub fn get_response(&mut self, stream_id: StreamId) -> HttpResult<Response<'static, 'static>> { panic!("STUB: not implemented") }

    pub fn get(&mut self,
               path: &[u8],
               extra_headers: &[Header])
               -> HttpResult<Response<'static, 'static>> { panic!("STUB: not implemented") }

    pub fn post(&mut self,
                path: &[u8],
                extra_headers: &[Header],
                body: Vec<u8>)
                -> HttpResult<Response<'static, 'static>> { panic!("STUB: not implemented") }

    fn new_stream<'n, 'v>(&self,
                          method: &'v [u8],
                          path: &'v [u8],
                          extras: &[Header<'n, 'v>],
                          body: Option<Vec<u8>>)
                          -> RequestStream<'n, 'v, DefaultStream> { panic!("STUB: not implemented") }

    #[inline]
    fn handle_next_frame(&mut self) -> HttpResult<()> { panic!("STUB: not implemented") }
}
