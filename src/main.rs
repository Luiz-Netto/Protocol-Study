use std::{io::Write, net::TcpListener};

fn main() {
    // open a socket and return a message telling the client the code is working

    let listener = TcpListener::bind("127.0.0.1:8089");

    let streams = match listener {
        Ok(connection) => connection,
        Err(description) => {
            eprintln!("Connection failed! Error: {}", description);
            return ();
        }
    };

    for connection in streams.incoming() {
        match connection {
            Ok(mut stream) => {
                println!("connected");
                stream.write_all(b"Successful connection!").unwrap_or(())
            }
            Err(error) => {
                eprintln!("Connection failed! Error: {}", error);
                return ();
            }
        }
    }

    return ();
}
