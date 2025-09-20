use tokio::net::{TcpListener, TcpStream};
use tokio::io::{copy_bidirectional, AsyncReadExt, AsyncWriteExt};
use std::io::Result;

#[tokio::main]
async fn main() -> Result<()> {
    let listener = TcpListener::bind("0.0.0.0:8080").await?;

    loop {
        let (mut client, addr) = listener.accept().await?;
        println!("сonnection from {}", addr);

        tokio::spawn(async move {
            let mut buf = [0u8; 1024];
            let n = client.read(&mut buf).await.unwrap();
            let request = String::from_utf8_lossy(&buf[..n]);

            let mut parts = request.split_whitespace();
            let _method = parts.next();
            let target = parts.next().unwrap_or("");

            let resp = b"HTTP/1.1 200\r\n\r\n";
            client.write_all(resp).await.unwrap();

            let mut server = TcpStream::connect(target).await.unwrap();
            let _ = copy_bidirectional(&mut client, &mut server).await;
        });
    }
}