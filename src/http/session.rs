
use std::marker::PhantomData;
use std::collections::HashMap;
use std::error::Error;
use std::io::Read;
use std::io::Cursor;
use std::iter::FromIterator;
use http::{StreamId, OwnedHeader, Header, HttpResult, ErrorCode, HttpError, ConnectionError};
use http::frame::{HttpSetting, PingFrame};
use http::connection::HttpConnection;

pub trait Session {
    
    fn new_data_chunk(&mut self,
                      stream_id: StreamId,
                      data: &[u8],
                      conn: &mut HttpConnection)
                      -> HttpResult<()>;
    
    fn new_headers<'n, 'v>(&mut self,
                           stream_id: StreamId,
                           headers: Vec<Header<'n, 'v>>,
                           conn: &mut HttpConnection)
                           -> HttpResult<()>;
    
    fn end_of_stream(&mut self, stream_id: StreamId, conn: &mut HttpConnection) -> HttpResult<()>;
    
    fn rst_stream(&mut self,
                  stream_id: StreamId,
                  error_code: ErrorCode,
                  conn: &mut HttpConnection)
                  -> HttpResult<()>;
    
    fn new_settings(&mut self,
                    settings: Vec<HttpSetting>,
                    conn: &mut HttpConnection)
                    -> HttpResult<()>;

    fn on_ping(&mut self, ping: &PingFrame, conn: &mut HttpConnection) -> HttpResult<()>;

    fn on_pong(&mut self, ping: &PingFrame, conn: &mut HttpConnection) -> HttpResult<()>;

    fn on_goaway(&mut self,
                 _last_stream_id: StreamId,
                 error_code: ErrorCode,
                 debug_data: Option<&[u8]>,
                 _conn: &mut HttpConnection)
                 -> HttpResult<()> { panic!("STUB: not implemented") }
}

pub struct StreamIter<'a, S: Stream + 'a>(Box<Iterator<Item = (&'a StreamId, &'a mut S)> + 'a>);

impl<'a, S> Iterator for StreamIter<'a, S>
    where S: Stream + 'a
{
    type Item = (&'a StreamId, &'a mut S);

    #[inline]
    fn next(&mut self) -> Option<(&'a StreamId, &'a mut S)> { panic!("STUB: not implemented") }
}

pub trait SessionState {
    
    type Stream: Stream;

    fn insert_outgoing(&mut self, stream: Self::Stream) -> StreamId;
    
    fn insert_incoming(&mut self, id: StreamId, stream: Self::Stream) -> Result<(), ()>;
    
    fn get_stream_ref(&self, stream_id: StreamId) -> Option<&Self::Stream>;
    
    fn get_stream_mut(&mut self, stream_id: StreamId) -> Option<&mut Self::Stream>;
    
    fn remove_stream(&mut self, stream_id: StreamId) -> Option<Self::Stream>;

    fn iter(&mut self) -> StreamIter<Self::Stream>;

    fn len(&self) -> usize;

    fn get_closed(&mut self) -> Vec<Self::Stream> { panic!("STUB: not implemented") }
}

pub struct Client;

pub struct Server;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Parity {
    Even,
    Odd,
}

impl Parity {
    
    fn of(stream_id: StreamId) -> Parity { panic!("STUB: not implemented") }
}

pub struct DefaultSessionState<T, S>
    where S: Stream
{
    
    streams: HashMap<StreamId, S>,
    
    next_stream_id: StreamId,
    
    outgoing_parity: Parity,
    
    _server_or_client: PhantomData<T>,
}

impl<T, S> DefaultSessionState<T, S>
    where S: Stream
{
    
    fn validate_incoming_parity(&self, stream_id: StreamId) -> bool { panic!("STUB: not implemented") }
}

impl<S> DefaultSessionState<Client, S>
    where S: Stream
{
    
    pub fn new() -> DefaultSessionState<Client, S> { panic!("STUB: not implemented") }
}

impl<S> DefaultSessionState<Server, S>
    where S: Stream
{
    
    pub fn new() -> DefaultSessionState<Server, S> { panic!("STUB: not implemented") }
}

pub fn default_client_state<S: Stream>() -> DefaultSessionState<Client, S> { panic!("STUB: not implemented") }

pub fn default_server_state<S: Stream>() -> DefaultSessionState<Server, S> { panic!("STUB: not implemented") }

impl<T, S> SessionState for DefaultSessionState<T, S>
    where S: Stream
{
    type Stream = S;

    fn insert_outgoing(&mut self, stream: Self::Stream) -> StreamId { panic!("STUB: not implemented") }

    fn insert_incoming(&mut self, stream_id: StreamId, stream: Self::Stream) -> Result<(), ()> { panic!("STUB: not implemented") }

    #[inline]
    fn get_stream_ref(&self, stream_id: StreamId) -> Option<&Self::Stream> { panic!("STUB: not implemented") }
    #[inline]
    fn get_stream_mut(&mut self, stream_id: StreamId) -> Option<&mut Self::Stream> { panic!("STUB: not implemented") }

    #[inline]
    fn remove_stream(&mut self, stream_id: StreamId) -> Option<Self::Stream> { panic!("STUB: not implemented") }

    #[inline]
    fn iter(&mut self) -> StreamIter<S> { panic!("STUB: not implemented") }

    #[inline]
    fn len(&self) -> usize { panic!("STUB: not implemented") }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum StreamState {
    Idle,
    ReservedLocal,
    ReservedRemote,
    Open,
    HalfClosedRemote,
    HalfClosedLocal,
    Closed,
}

#[derive(Debug)]
pub enum StreamDataError {
    
    Closed,
    
    Other(Box<Error + Send + Sync>),
}

impl<E> From<E> for StreamDataError
    where E: Error + Send + Sync + 'static
{
    fn from(err: E) -> StreamDataError { panic!("STUB: not implemented") }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum StreamDataChunk {
    
    Chunk(usize),
    
    Last(usize),
    
    Unavailable,
}

pub trait Stream {
    
    fn new_data_chunk(&mut self, data: &[u8]);
    
    fn set_headers<'n, 'v>(&mut self, headers: Vec<Header<'n, 'v>>);
    
    fn set_state(&mut self, state: StreamState);

    fn on_rst_stream(&mut self, _error_code: ErrorCode) { panic!("STUB: not implemented") }

    fn get_data_chunk(&mut self, buf: &mut [u8]) -> Result<StreamDataChunk, StreamDataError>;

    fn state(&self) -> StreamState;

    fn close(&mut self) { panic!("STUB: not implemented") }
    
    fn close_local(&mut self) { panic!("STUB: not implemented") }
    
    fn close_remote(&mut self) { panic!("STUB: not implemented") }
    
    fn is_closed(&self) -> bool { panic!("STUB: not implemented") }
    
    fn is_closed_local(&self) -> bool { panic!("STUB: not implemented") }
    
    fn is_closed_remote(&self) -> bool { panic!("STUB: not implemented") }
}

#[derive(Clone)]
pub struct DefaultStream {
    
    pub stream_id: Option<StreamId>,
    
    pub headers: Option<Vec<Header<'static, 'static>>>,
    
    pub body: Vec<u8>,
    
    pub state: StreamState,
    
    data: Option<Cursor<Vec<u8>>>,
}

impl DefaultStream {
    
    pub fn new() -> DefaultStream { panic!("STUB: not implemented") }

    pub fn with_id(stream_id: StreamId) -> DefaultStream { panic!("STUB: not implemented") }

    #[inline]
    pub fn set_full_data(&mut self, data: Vec<u8>) { panic!("STUB: not implemented") }
}

impl Stream for DefaultStream {
    fn new_data_chunk(&mut self, data: &[u8]) { panic!("STUB: not implemented") }

    fn set_headers<'n, 'v>(&mut self, headers: Vec<Header<'n, 'v>>) { panic!("STUB: not implemented") }

    fn set_state(&mut self, state: StreamState) { panic!("STUB: not implemented") }

    fn state(&self) -> StreamState { panic!("STUB: not implemented") }

    fn get_data_chunk(&mut self, buf: &mut [u8]) -> Result<StreamDataChunk, StreamDataError> { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod tests {
    use super::{Stream, DefaultSessionState, DefaultStream, StreamDataChunk, StreamDataError,
                SessionState, Parity};
    use super::Client as ClientMarker;
    use super::Server as ServerMarker;
    use http::{ErrorCode, Header};
    use http::tests::common::TestStream;

    #[test]
    fn test_parity_sanity_check() {
        assert_eq!(Parity::of(1), Parity::Odd);
        assert_eq!(Parity::of(2), Parity::Even);
        assert_eq!(Parity::of(301), Parity::Odd);
        assert_eq!(Parity::of(418), Parity::Even);
    }

    #[test]
    fn test_default_session_state_client() {
        let mut state = DefaultSessionState::<ClientMarker, TestStream>::new();
        
        assert_eq!(state.insert_outgoing(TestStream::new()), 1);
        assert_eq!(state.insert_outgoing(TestStream::new()), 3);
        
        assert!(state.insert_incoming(2, TestStream::new()).is_ok());
        assert!(state.insert_incoming(3, TestStream::new()).is_err());
    }

    #[test]
    fn test_default_session_state_server() {
        let mut state = DefaultSessionState::<ServerMarker, TestStream>::new();
        
        assert_eq!(state.insert_outgoing(TestStream::new()), 2);
        assert_eq!(state.insert_outgoing(TestStream::new()), 4);
        
        assert!(state.insert_incoming(2, TestStream::new()).is_err());
        assert!(state.insert_incoming(3, TestStream::new()).is_ok());
    }

    #[test]
    fn test_default_session_state() {
        fn new_mock_state() -> DefaultSessionState<ClientMarker, TestStream> {
            DefaultSessionState::<ClientMarker, _>::new()
        }

        {
            
            let mut state = new_mock_state();
            let assigned_id = state.insert_outgoing(TestStream::new());
            assert_eq!(assigned_id, 1);
        }
        {
            
            let mut state = new_mock_state();
            let id = state.insert_outgoing(TestStream::new());

            let _ = state.remove_stream(id).unwrap();
        }
        {
            
            let mut state = new_mock_state();
            state.insert_outgoing(TestStream::new());

            assert!(state.remove_stream(101).is_none());
        }
        {
            
            let mut state = new_mock_state();
            state.insert_outgoing(TestStream::new());
            assert!(state.get_stream_ref(3).is_none());
        }
        {
            
            let mut state = new_mock_state();
            state.insert_outgoing(TestStream::new());
            state.insert_outgoing(TestStream::new());
            state.insert_outgoing(TestStream::new());

            let mut stream_ids: Vec<_> = state.iter().map(|(&id, _)| id).collect();
            stream_ids.sort();

            assert_eq!(vec![1, 3, 5], stream_ids);
        }
        {
            
            let mut state = new_mock_state();

            assert_eq!(state.iter().collect::<Vec<_>>().len(), 0);
        }
        {
            
            let mut state = new_mock_state();
            state.insert_outgoing(TestStream::new());
            state.insert_outgoing(TestStream::new());
            state.insert_outgoing(TestStream::new());
            
            state.get_stream_mut(1).unwrap().close();
            state.get_stream_mut(5).unwrap().close();

            let closed = state.get_closed();

            assert_eq!(state.streams.len(), 1);
            
            assert_eq!(closed.len(), 2);
        }
    }

    #[test]
    fn test_default_stream_get_data() {
        
        let mut buf = Vec::with_capacity(2);
        unsafe {
            buf.set_len(2);
        }

        {
            
            let mut stream = DefaultStream::new();
            let res = stream.get_data_chunk(&mut buf).ok().unwrap();
            assert_eq!(res, StreamDataChunk::Unavailable);
        }
        {
            
            let mut stream = DefaultStream::new();
            stream.close();
            let res = stream.get_data_chunk(&mut buf).err().unwrap();
            assert!(match res {
                StreamDataError::Closed => true,
                _ => false,
            });
        }
        {
            
            let mut stream = DefaultStream::new();
            stream.close_local();
            let res = stream.get_data_chunk(&mut buf).err().unwrap();
            assert!(match res {
                StreamDataError::Closed => true,
                _ => false,
            });
        }
        {
            let mut stream = DefaultStream::new();
            stream.set_full_data(vec![1, 2, 3, 4]);

            let res = stream.get_data_chunk(&mut buf).ok().unwrap();
            assert_eq!(res, StreamDataChunk::Chunk(2));
            assert_eq!(buf, vec![1, 2]);

            let res = stream.get_data_chunk(&mut buf).ok().unwrap();
            assert_eq!(res, StreamDataChunk::Last(2));
            assert_eq!(buf, vec![3, 4]);

            let res = stream.get_data_chunk(&mut buf).err().unwrap();
            assert!(match res {
                StreamDataError::Closed => true,
                _ => false,
            });
        }
        {
            let mut stream = DefaultStream::new();
            stream.set_full_data(vec![1, 2, 3, 4, 5]);

            let res = stream.get_data_chunk(&mut buf).ok().unwrap();
            assert_eq!(res, StreamDataChunk::Chunk(2));
            assert_eq!(buf, vec![1, 2]);

            let res = stream.get_data_chunk(&mut buf).ok().unwrap();
            assert_eq!(res, StreamDataChunk::Chunk(2));
            assert_eq!(buf, vec![3, 4]);

            let res = stream.get_data_chunk(&mut buf).ok().unwrap();
            assert_eq!(res, StreamDataChunk::Last(1));
            assert_eq!(&buf[..1], &vec![5][..]);
        }
        {
            
            let mut stream = DefaultStream::new();
            stream.set_full_data(vec![]);

            let res = stream.get_data_chunk(&mut buf).ok().unwrap();
            assert_eq!(res, StreamDataChunk::Last(0));
        }
    }

    #[test]
    fn test_default_stream_get_data_after_rst() {
        let mut buf = vec![0; 2];
        let mut stream = DefaultStream::new();
        stream.set_full_data(vec![1, 2, 3, 4, 5]);

        let res = stream.get_data_chunk(&mut buf).ok().unwrap();
        assert_eq!(res, StreamDataChunk::Chunk(2));
        assert_eq!(buf, vec![1, 2]);

        stream.on_rst_stream(ErrorCode::Cancel);
        
        assert!(match stream.get_data_chunk(&mut buf) {
            Err(StreamDataError::Closed) => true,
            _ => false,
        });
    }

    #[test]
    
    fn test_second_header_call() {
        let mut stream = DefaultStream::new();

        let headers1 = vec![Header::new(b"Foo", b"Bar")];
        let headers2 = vec![Header::new(b"Baz", b"Bop")];

        stream.set_headers(headers1);
        stream.set_headers(headers2);

        assert!(stream.headers.is_some());
        let headers = stream.headers.unwrap();

        assert_eq!(headers.len(), 2);
        
        assert_eq!(headers[0].clone().name.into_owned(), b"Foo");
        assert_eq!(headers[1].clone().name.into_owned(), b"Baz");

        assert_eq!(headers[0].clone().value.into_owned(), b"Bar");
        assert_eq!(headers[1].clone().value.into_owned(), b"Bop");
    }
}
