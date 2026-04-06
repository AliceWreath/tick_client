use std::sync::Arc;
use tokio::net::UdpSocket;
use network_packages::PackageHeader;
use text_messages::MessagePackage;
use network_packages::Package;

const DEFAULT_SERVER_ADDR: &str = "127.0.0.1:55555";
const DEFAULT_MESSAGE_COUNT: usize = 5;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    MessagePackage::register_package_type();

    let args: Vec<String> = std::env::args().collect();
    let server_addr = args.get(1).map(String::as_str).unwrap_or(DEFAULT_SERVER_ADDR);
    let message_count: usize = args
        .get(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_MESSAGE_COUNT);

    let addr: std::net::SocketAddr = server_addr.parse().expect("Invalid server address");
    let socket = Arc::new(UdpSocket::bind("0.0.0.0:0").await?);

    println!("tick_client bound to {}", socket.local_addr()?);
    println!("Sending {} message(s) to {}", message_count, server_addr);

    for i in 1..=message_count {
        let mut header = PackageHeader::new();
        header.set_package_type('m');
        header.set_time();

        let mut body = MessagePackage::new();
        body.set_body(&format!("Test message {} of {}", i, message_count));

        let t = std::time::Instant::now();
        match network_packages::send_package(&socket, &addr, &header, &body).await {
            Ok(bytes) => println!("[{}/{}] sent {} bytes ({:?})", i, message_count, bytes, t.elapsed()),
            Err(e)    => eprintln!("[{}/{}] send error: {}", i, message_count, e),
        }

        let mut buf = vec![0u8; 1024];
        let received = socket.recv(&mut buf).await?; // Wait for response
        buf.truncate(received);

        let response = network_packages::deserialize_package(buf);
        let response = match response {
            Some(pkg) => pkg,
            None => {
                eprintln!("Failed to deserialize response");
                continue;
            }            
        };
        if let Some(msg) = response.as_any().downcast_ref::<MessagePackage>() {
            println!("Response body: {}", msg.body());
        } else {
        eprintln!("Unexpected package type: {}", response.package_type());
        }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }

    println!("Done.");
    Ok(())
}