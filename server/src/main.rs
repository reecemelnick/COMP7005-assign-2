use std::net::{TcpListener, TcpStream};
use std::io::prelude::*;

use std::env;

use encryption;

fn handle_client(stream: &mut TcpStream) {
    let mut request = String::new(); 
    
    match stream.read_to_string(&mut request) {
        Ok(bytes) => bytes,
        Err(err) => panic!("Reading from client failed: {}", err),
    };

    let request_parts:Vec<&str> = request.split("~").collect();

    let encrypted_message:String = encryption::vingenere(&request_parts[1], &request_parts[0]);
    println!("{} ", encrypted_message);

    send_encrypted(stream, encrypted_message);
}

fn send_encrypted(stream: &mut TcpStream, message:String) {
    match stream.write(message.as_bytes()) {
        Ok(bytes) => bytes,
        Err(err) => panic!("Failed to write back to client: {}", err),
    };
}

fn listen_for_connections() -> std::io::Result<()> {
    let args = handle_arguments();
    let ip_plus_port = format!("{}:{}", args[1], args[2]);
    let listener = TcpListener::bind(ip_plus_port)?; // pass in IP

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                handle_client(&mut stream);
            }
            Err(err) => { println!("It failed: {}", err) }
        }
    }
    Ok(())
}

fn handle_arguments() -> Vec<String> {
    let args:Vec<String> = env::args().collect();
    if args.len() != 3 {
        println!("Invalid arguments. Should be: ./server <ip> <port>");
        std::process::exit(1);
    }
    return args;
}

fn main() {
    match listen_for_connections() {
        Ok(res) => res,
        Err(err) => panic!("Failed to listen to connections: {}", err),
    };
}
