use std::env;
use std::io::prelude::*;
use std::net::TcpStream;

use encryption;

fn connect_to_server(args:Vec<String>) -> std::io::Result<()> {
    let ip_plus_port = format!("{}:{}", args[3], args[4]);
    let mut stream = TcpStream::connect(ip_plus_port)?;

    let message_plus_key = format!("{}~{}", args[1], args[2]);
    send_message(&mut stream, message_plus_key);

    let encrypted_message = read_encrypted_message(&mut stream);

    println!("Encrypted: {}", encrypted_message);

    let reverse_key = encryption::get_reverse_key(&args[2]);
    let decrypted_message = encryption::vingenere(&reverse_key.as_str(), &encrypted_message);

    println!("Decrypted Message: {}", decrypted_message);

    Ok(())
}

fn read_encrypted_message(connection: &mut TcpStream) -> String {
    let mut encrypted_response = String::new();
    match connection.read_to_string(&mut encrypted_response) {
        Ok(bytes) => bytes,
        Err(err) => panic!("Could not read from server: {}", err),
    };

    encrypted_response
}

fn send_message(connection:&mut TcpStream, payload: String) {

    match connection.write(payload.as_bytes()) {
        Ok(bytes) => bytes,
        Err(err) => panic!("Failed to send bytes to server: {}", err),
    };

    match connection.shutdown(std::net::Shutdown::Write) {
        Ok(shut) => shut,
        Err(err) => panic!("Failed to shutdown write portion of socket: {}", err),
    };
}

fn handle_arguments() -> Vec<String> {
    let args:Vec<String> = env::args().collect();
    if args.len() != 5 {
        println!("Invalid arguments. Should be: ./client <\"message\"> <key> <ip> <port>");
        std::process::exit(1);
    }

    if encryption::contains_non_alpha(&args[2]) {
        println!("Error: <key> must not contain any special characters");
        std::process::exit(1);
    }

    return args;
}

fn main() {
    let args = handle_arguments();
    match connect_to_server(args) {
        Ok(res) => res,
        Err(err) => panic!("Faild to connected to server: {}", err),
    };
}
