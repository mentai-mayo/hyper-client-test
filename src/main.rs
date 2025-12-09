use http_body_util::{ BodyExt as _, Empty};
use hyper::{ Request, Uri, body::Bytes, client, header };
use hyper_util::rt::TokioIo;
use tokio::{ io::{ AsyncWriteExt as _, self }, net::TcpStream, task };

const HTTP_DEFAULT_PORT: u16 = 80;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    // Parse URL
    let url: Uri = "http://jsonplaceholder.typicode.com/todos".parse()?;

    // Get host/port
    let host: &str = url.host().expect("URI has no host.");
    let port: u16 = url.port_u16().unwrap_or(HTTP_DEFAULT_PORT);

    let addr: &str = &format!("{}:{}", host, port);

    // Open TCP connection
    let stream: TcpStream = TcpStream::connect(addr).await?;
    let io: TokioIo<TcpStream> = TokioIo::new(stream);

    // Create Hyper client
    let (mut sender, conn) = client::conn::http1::handshake(io).await?;

    // Spawn task
    task::spawn(async move {
        if let Err(err) = conn.await {
            println!("Connection failed: {:?}", err);
        }
    });

    let authority = url.authority().unwrap().clone();

    let req = Request::builder()
        .uri(url)
        .header(header::HOST, authority.as_str())
        .body(Empty::<Bytes>::new())?;

    let mut res = sender.send_request(req).await?;

    println!("Response status: {}", res.status());

    while let Some(next) = res.frame().await {
        let frame = next?;
        if let Some(chunk) = frame.data_ref() {
            io::stdout().write_all(chunk).await?;
        }
    }

    Ok(())
}
