use std::io;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt};

const HEADER_TIMEOUT: Duration = Duration::from_secs(5);
const HEADER_LIMIT: usize = 16 * 1024;

pub(crate) async fn read_request_headers(stream: &mut (impl AsyncRead + Unpin)) -> io::Result<()> {
    tokio::time::timeout(HEADER_TIMEOUT, async {
        let mut suffix = [0; 4];
        for _ in 0..HEADER_LIMIT {
            suffix.rotate_left(1);
            suffix[3] = stream.read_u8().await?;
            if suffix == *b"\r\n\r\n" {
                return Ok(());
            }
        }
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "request headers exceed fixture limit",
        ))
    })
    .await
    .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "fixture request header timeout"))?
}

#[tokio::test(start_paused = true)]
async fn stalled_header_times_out_at_virtual_deadline() {
    let (_sender, mut receiver) = tokio::io::duplex(16);
    let start = tokio::time::Instant::now();
    let error = read_request_headers(&mut receiver)
        .await
        .expect_err("stalled header");
    assert_eq!(error.kind(), io::ErrorKind::TimedOut);
    assert_eq!(start.elapsed(), HEADER_TIMEOUT);
}

#[tokio::test]
async fn closed_partial_header_reports_unexpected_eof() {
    let mut request = &b"GET / HTTP/1.1\r\n"[..];
    let error = read_request_headers(&mut request)
        .await
        .expect_err("incomplete header");
    assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
}

#[tokio::test]
async fn header_limit_accepts_final_delimiter_and_preserves_body() {
    let mut bytes = vec![b'x'; HEADER_LIMIT - 4];
    bytes.extend_from_slice(b"\r\n\r\nbody");
    let mut input = &bytes[..];
    read_request_headers(&mut input).await.expect("exact limit");
    assert_eq!(input, b"body");

    bytes.insert(0, b'x');
    let error = read_request_headers(&mut &bytes[..])
        .await
        .expect_err("over limit");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
}

#[tokio::test(start_paused = true)]
async fn incomplete_headers_wait_while_an_independent_peer_finishes() {
    use tokio::io::AsyncWriteExt;

    let (mut writer, mut reader) = tokio::io::duplex(64);
    writer
        .write_all(b"GET / HTTP/1.1\r\n")
        .await
        .expect("partial request");
    {
        let pending = read_request_headers(&mut reader);
        tokio::pin!(pending);
        tokio::select! {
            biased;
            result = &mut pending => panic!("partial request completed: {result:?}"),
            () = async {} => {}
        }
        let mut other = &b"GET /other HTTP/1.1\r\n\r\nseparate"[..];
        read_request_headers(&mut other)
            .await
            .expect("independent request");
        assert_eq!(other, b"separate");
        writer.write_all(b"\r\n").await.expect("finish request");
        pending.await.expect("completed request");
    }
    drop(reader);
    assert_eq!(
        writer
            .write(b"x")
            .await
            .expect_err("reader released")
            .kind(),
        io::ErrorKind::BrokenPipe
    );
}
