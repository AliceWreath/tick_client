use std::sync::Arc;
use tokio::net::UdpSocket;
//use network_packages::*;
use movement_packages::*;
use package_builder::*;

const DEFAULT_SERVER_ADDR: &str = "127.0.0.1:55555";
const DEFAULT_MESSAGE_COUNT: usize = 5;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let server_addr = args
        .get(1)
        .map(String::as_str)
        .unwrap_or(DEFAULT_SERVER_ADDR);
    let message_count: usize = args
        .get(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_MESSAGE_COUNT);

    let addr: std::net::SocketAddr = server_addr.parse().expect("Invalid server address");
    let socket = Arc::new(UdpSocket::bind("0.0.0.0:0").await?);

    println!("tick_client bound to {}", socket.local_addr()?);
    println!("Sending {} message(s) to {}", message_count, server_addr);

    for i in 1..=message_count {
        /*let mut message = TextPackage::new();
        message.set_text(&format!("Test message {} of {}", i, message_count));
        message.update_timestamp();


        let t = std::time::Instant::now();
        match socket.send_to(&message.serialize_package(), &addr).await {
            Ok(bytes) => println!("[{}/{}] sent {} bytes ({:?})", i, message_count, bytes, t.elapsed()),
            Err(e)    => eprintln!("[{}/{}] send error: {}", i, message_count, e),
        }

        let mut buf = vec![0u8; 1024];
        let (received, _) = socket.recv_from(&mut buf).await?; // Wait for response
        buf.truncate(received);

        let mut response = TextPackage::new();
        response.deserialize_package(&buf);
        println!("Response body: {}", response.package_text());
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;*/
        let package = NetworkPackageBuilder::new(PackageTypes::Text);
        let package = package.add_component(NetworkPackageComponents::Text(String::from("Hello")));
        let package =
            package.add_component(NetworkPackageComponents::Text(String::from("from the")));
        let package =
            package.add_component(NetworkPackageComponents::Text(String::from("client!")));
        let package = package.build();
        let bytes = package.serialize();
        let t = std::time::Instant::now();
        match socket.send_to(&bytes, &addr).await {
            Ok(bytes) => println!(
                "[{}/{}] sent {} bytes ({:?})",
                i,
                message_count,
                bytes,
                t.elapsed()
            ),
            Err(e) => eprintln!("{e}"),
        }

        let package = MovementNetworkPackageBuilder::default();
        let package = package.add_inputs((0.23, -1.0), true, false, false).await;
        let package = package.build();
        let bytes = package.serialize();
        match socket.send_to(&bytes, &addr).await {
            Ok(bytes) => println!(
                "[{}/{}] send {} bytes ({:#?})",
                i,
                message_count,
                bytes,
                t.elapsed()
            ),
            Err(e) => eprintln!("{e}"),
        }

        let mut buf = vec![0u8; 1024];
        let (received, _) = socket.recv_from(&mut buf).await?;
        buf.truncate(received);
        let recv_package: NetworkPackage = NetworkPackage::default();
        let recv_package = recv_package.deserialize(&buf);
        println!("received {received} bytes:\n {:#?}", recv_package);
    }

    println!("Done.");
    Ok(())
}
