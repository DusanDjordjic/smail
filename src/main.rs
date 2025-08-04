use std::io::{Read, Write};

const PORT: u16 = 9090;
const HOST: &'static str = "0.0.0.0";

struct Connection {
    stream: std::net::TcpStream,
}

impl Connection {
    fn new(stream: std::net::TcpStream) -> Self {
        Self { stream: stream }
    }
}

fn main() {
    let listen_address = format!("{}:{}", HOST, PORT);

    let listener = match std::net::TcpListener::bind(&listen_address) {
        Ok(l) => l,
        Err(err) => {
            println!("error while creating tcp listener, {}", err);
            return;
        }
    };

    // https://doc.rust-lang.org/std/net/struct.TcpListener.html#examples-5
    for incoming in listener.incoming() {
        let tcp_stream = match incoming {
            Ok(tcp_stream) => tcp_stream,
            Err(err) => {
                println!("error while accepting connection, {}", err);
                return;
            }
        };
        let conn = Connection::new(tcp_stream);

        // https://doc.rust-lang.org/std/thread/fn.spawn.html
        // If the join handle is dropped, the spawned thread will implicitly be detached
        _ = std::thread::spawn(move || {
            handle_connection(conn);
        });
    }
}

fn handle_connection(mut conn: Connection) {
    let mut reader = std::io::BufReader::new(&conn.stream);

    let mut input_buffer: Vec<u8> = Vec::with_capacity(8192);
    input_buffer.resize(8192, 0u8);

    let read = match reader.read(&mut input_buffer) {
        Ok(read) => read,
        Err(err) => {
            println!("failed to read data, {}", err);
            return;
        }
    };

    unsafe {
        println!(
            "read data {} LEN: {:?}",
            read,
            std::str::from_utf8_unchecked(&input_buffer[0..read])
        );
    }

    let s = "HTTP/1.1 200 OK\r\nContent-Length: 18\r\nContent-Type: text/plain\r\n\r\nHello From SMail!\n\r\n";
    let sent = match conn.stream.write(s.as_bytes()) {
        Ok(sent) => sent,
        Err(err) => {
            println!("failed to send data {}", err);
            return;
        }
    };

    println!("sent data {}", sent);
}
