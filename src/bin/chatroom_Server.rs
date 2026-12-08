/*
    Chatroom Protocal Text File --


    GENERAL SPECIFICS
        - Text is encoded as UTF-8
        - Username is 1 - 16 charecters
            - possible charecters: a-z, A-Z, 0-9
            - usernames ARE CASE-SENSITIVE
        - A message i between 0-1000 charecters
            - Spaces in a message ARE a part of the message
            - A message CANNOT contain a carriage return(U+000D)
                or a line feed(U+000A)
        - Username and message lengths DO NOT include:
            - command word
            - separating spaces
            - the lime terminator
        - Command words ARE UPPERCASE
        - EVERY protocol line ends with newline:
            - status replies, client commands and messages the server pushes
            - A newline is the two bites 0x0D 0x0A (\r\n)
            - A bare line feed DOES NOT end a line
            - 
    Chatroom Project -- Server
    
        - MULTITHREADED
        - port numnber to listen to: 3500

    IP addr - 127.0.0.0
        -- just the ip addr of host running code

    Have membership set up by THURSDAY!!!
        -- if membership does not work it could CRASH the system

        # code that will allow enter of protocol commands(JOIN,PRIVATE,PUBLIC,EXIT)
            # server will output these commands
        # When a client JOINS, the mebership list of usernames will outpu
        # Enter protocal for exit, then output membership for when cliet has exited
        
        LOOK AT HTTP/HTTPS homework to look at how to check 
        if username is valid
 
    MEMBERSHIP DEF
        - keep check of users currently in chatroom
            JOIN ARABELLA {Arabella} -- Arabella Joined
            JOIN Zaquel {Arabella, Zaquel} -- Zaquell Joined
            JOIN Franklyn {Arabella, Zaquel, Franklyn} -- Franklyn Joined
            EXIT Franklyn {Arabella, Zaquel} -- Franklyn left the chatroom
            JOIN Caden {Arabella, Zaquel, Caden}
            JOIN Tawana {Arabella, Zaquel, Caden, Tawana}
            EXIT Caden {Arabella, Zaquel, Tawana}

        - want it to send info back to client

        - If everyone leaves, the server will still remain open(always running)

    PUBLIC AND PRIVATE MESSAGES
        -- send info between client and server, 
        -- send info between clients??

        -- public must be tested THOUROULY
            FORMAT: PUBLIC <from username><message><newline> 
            -- make sure EVERY MEMBER is getting the message
            -- when someone LEAVES messeges should no longer try to send messeges to that person
        -- private it is fairly "simple" in comparaison
            FORMAT: PRIVATE <to username><message><newline> -- sending
            FROMAT: PRIVATE <from username><message><newline> -- reciving
                -- must enter a code to allow connection for private messaging request??



    -- want to send STATUS CODES

    ULTIMETLY
        - will be able to get server to put into container to put in a docker container

        */
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

pub const PORT: u16 = 3500;

type Clients = Arc<Mutex<HashMap<usize, (String, TcpStream)>>>;

const JOINED_STATUS: u16 = 100;
const IN_USE_STATUS: u16 = 101;
const TOO_LONG_STATUS: u16 = 102;
const INVALID_CHARACTER_STATUS: u16 = 103;
const MISSING_OR_EMPTY_STATUS: u16 = 104;

const EXITED_STATUS: u16 = 200;

const PUBLIC_MESSAGE_ACCEPTED: u16 = 300;
const PUBLIC_MESSAGE_TOO_LONG: u16 = 301;

const PRIVATE_MESSAGE_ACCEPTED: u16 = 400;
const USERNAME_NOT_FOUND: u16 = 401;
const PRIVATE_MESSAGE_TOO_LONG: u16 = 402;
const INVALID_RECIPIENT_USERNAME: u16 = 403;

const ERROR_STAUTS: u16 = 500;

fn main() {
//The default port.
    let listener = match TcpListener::bind(("0.0.0.0", PORT)) {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("{ERROR_STAUTS} Failed to bind: {e}");
            return;
        }
    };
    
    println!("Sever is listening on port {PORT}");
    
    //Stores the Clients
    let clients: Clients = Arc::new(Mutex::new(HashMap::new()));
    // Generates UNIQUE client IDs
    
    let client_counter = Arc::new(AtomicUsize::new(0));

    for stream in listener.incoming() {
        match stream {
            Ok(client) => {
                let client_id = client_counter.fetch_add(1, Ordering::SeqCst);
                println!("\nIncomming connection: {:?}",client.peer_addr());
            
                let clients_clone = Arc::clone(&clients);

                let reader_stream = match client.try_clone() {
                    Ok(stream) => stream,
                    Err(e) => {
                        eprintln!("{ERROR_STAUTS} Failed to clone socket: {e}");
                        continue;
                    }
                };

                thread::spawn(move || {
                    handle_client(
                        client_id,
                        reader_stream,
                        clients_clone
                    );
                });
                
            }

            Err(e) => {
                eprintln!("{ERROR_STAUTS} Connection error: {e}");
            }
        }
    }
} // end of main

fn is_valid_username(username: &str) -> bool {
                        !username.is_empty() &&
                        username.chars().all(|c| { c.is_ascii_alphanumeric()})
} // end of is_valid_username

fn handle_client (
    client_id: usize,
    stream: TcpStream,
    clients: Clients
) {
    // create the buffer reader
    let mut reader = BufReader::new(stream);
    let mut message = String::new();
    let mut joined = false;

    // continously recive client messages
    loop {
            message.clear();

            match reader.read_line(&mut message) {
                Ok(bytes) if bytes > 0 => {
                    let message = message.trim_end_matches(
                        &['\r','\n'][..]
                    );

                    if !joined{
                        if let Some(username) = message.strip_prefix("JOIN ") {

                            let username = username.trim();
                            if username.is_empty()
                            {
                                if let Err(r) = writeln!(reader.get_ref(), "{MISSING_OR_EMPTY_STATUS} You did not enter a username"){
                                    eprintln!("{ERROR_STAUTS} Failed to send message: {r}");
                                    break;
                                }
                                continue;
                            }

                            if username.len() > 16{
                                if let Err(r) = writeln!(reader.get_ref(), "{TOO_LONG_STATUS} You're username was too long. Max characters is 16"){
                                    eprintln!("{ERROR_STAUTS} Failed to send message: {r}");
                                    break;
                                }
                                continue;
                            }

                            if !is_valid_username(username) && !username.is_empty(){
                                if let Err(r) = writeln!(reader.get_ref(), "{INVALID_CHARACTER_STATUS} You're username  contains an invalid charecter. Make sure it only contains characters a-z, A-Z and/or 0-9"){
                                    eprintln!("{ERROR_STAUTS} Failed to send message: {r}");
                                    break;
                                }
                                continue;
                            }

                            let mut clients_lock = clients.lock().unwrap();

                            if clients_lock.values().any(|(name, _) | name == username)
                            {
                                if let Err(r) = writeln!(reader.get_ref(), "{IN_USE_STATUS} Username {username} is already in use"){
                                    eprintln!("{ERROR_STAUTS} Failed to send message: {r}");
                                    break;
                                }
                                continue;
                                
                            }

                            if let Err(r) = writeln!(reader.get_ref(), "{JOINED_STATUS} You have succesfully joined the chatroom!"){
                                eprintln!("{ERROR_STAUTS} Failed to send message: {r}");
                                continue;            
                            }

                            let write_stream = match reader.get_ref().try_clone()
                            {
                                Ok(stream) => stream,

                                Err(e) => {
                                    eprintln!("{ERROR_STAUTS} Failed to clone socket: {e}");
                                    break;
                                }
                            };

                            clients_lock.insert(client_id, (username.to_string(), write_stream));

                            joined = true;

                            let notification = format!("{username} joined the chatroom");
                            println!("\nCurrent members connected: ");

                            for(_, (name, _)) in clients_lock.iter() {
                                println!("- {name}");
                            }
                            drop(clients_lock);
                            broadcast_message(&notification, &clients);
                            println!("\n{notification}");
                            
                        } // end of if !joined

                        else {
                            println!("User {client_id} must JOIN before you can message.");
                            break;
                        }
                    }

                    else if message == "EXIT" {
                        println!("\nClient {client_id} requested to leave.");
                        if let Err(r) = writeln!(reader.get_ref(), "{EXITED_STATUS} You have been successfully logged out"){
                                    eprintln!("{ERROR_STAUTS} Failed to send message: {r}");
                                }
                        break;
                    }

                    else if let Some(text) = message.strip_prefix("PUBLIC ") {
                        println!("RAW MESSAGE: {:?}", message);
                        if message.strip_prefix("PUBLIC ").expect("REASON").chars().count() > 1000{
                            if let Err(r) = writeln!(reader.get_ref(), "{PUBLIC_MESSAGE_TOO_LONG} Your message was too long, must be under 1000 characters"){
                                    eprintln!("{ERROR_STAUTS} Failed to send message: {r}");
                                    break;
                                }
                                continue;
                        }
                        else{
                            if let Err(r) = writeln!(reader.get_ref(), "{PUBLIC_MESSAGE_ACCEPTED} Your message was sent successfully"){
                                    eprintln!("{ERROR_STAUTS} Failed to send message: {r}");
                                    break;
                                }
                        }


                        let clients_lock = clients.lock().unwrap();

                        if let Some((username, _)) = clients_lock.get(&client_id) {
                            let notification = format!("{username}: {text}");
                            drop(clients_lock);
                            broadcast_message(&notification, &clients);
                            println!("\n{notification}");
                        }
                    }

                    else if let Some(remaining) = message.strip_prefix("PRIVATE "){
                        if message.strip_prefix("PRIVATE ").expect("REASON").chars().count() > 1000{
                            if let Err(r) = writeln!(reader.get_ref(), "{PRIVATE_MESSAGE_TOO_LONG} Your message was too long, must be under 1000 characters"){
                                    eprintln!("{ERROR_STAUTS} Failed to send message: {r}");
                                    break;
                                }
                                continue;
                        }

                        else{
                             if let Err(r) = writeln!(reader.get_ref(), "{PRIVATE_MESSAGE_ACCEPTED} Your message was sent successfully"){
                                    eprintln!("{ERROR_STAUTS} Failed to send message: {r}");
                                    break;
                                }
                        }
                        
                        let clients_lock = clients.lock().unwrap();
                        let mut parts = remaining.splitn(2, ' ');

                        let recipient = match parts.next() {
                            Some(name) => name, 
                            None => continue
                        };

                        let text = match parts.next() {
                            Some(text) => text,
                            None => continue
                        };

                        if let Some((sender, _)) = clients_lock.get(&client_id) {
                            let sender_name = sender.clone();

                            drop(clients_lock);

                            private_message(
                                &sender_name,
                                reader.get_mut(),
                                recipient,
                                text,
                                &clients,
                            );

                            println!(
                                "[PRIVATE] {sender_name} -> {recipient}: {text}"
                            );
                        }
                    }

                    else {
                        println!("Invalid protocal from {client_id}")
                    }
                }

                Ok(_) => {
                    println!("Client {client_id} disconnected.");
                    break;
                }

                Err(e) => {
                    eprintln!("{ERROR_STAUTS} Reading error: {e}");
                    break;
                }
            }
        }
        let mut clients_lock = clients.lock().unwrap();

        if let Some((username, _)) = clients_lock.remove(&client_id) {
            let notification = format!(
                "\n{username} left the chatroom!"
            );
            println!("\n{notification}");
            
            println!("\nUpdated membership:");

            for(_, (name, _)) in clients_lock.iter() {
                println!("- {name}");
            }

            drop(clients_lock);
            broadcast_message(&notification, &clients);
        }
    } //end of handle client

fn broadcast_message(message: &str, clients: &Clients) {
    let mut clients_lock = clients.lock().unwrap();

    for(client_id, (username, stream)) in clients_lock.iter_mut() {
        if let Err(e) = writeln!(stream, "{message}") {
            eprintln!("{ERROR_STAUTS} Failed to send message to {username}(ID {client_id}): {e}");
        }
    }
}// end of brodcast funciton

fn private_message(
    sender: &str,
    sender_stream: &mut TcpStream,
    recipient: &str,
    text: &str,
    clients: &Clients
){
    let mut clients_lock = clients.lock().unwrap();
    let mut found = false;

    for(_, (username, stream)) in clients_lock.iter_mut() {
        if username == recipient {
            found = true;
            let message = format!(
                "[PRIVATE] {sender}: {text}"
            );

            if let Err(e) = writeln!(stream, "{message}") {
                eprintln!(
                    "{ERROR_STAUTS} Failed to send private message to {recipient}: {e}"
                );
            }
            return;
        }
    }

    if !found {
        if let Err(r) = writeln!(sender_stream, "{USERNAME_NOT_FOUND} There are currently no joined users with that username"){
            eprintln!("{ERROR_STAUTS} Failed to send message: {r}");
            }
        }

    if recipient.is_empty()
        {
            if let Err(r) = writeln!(sender_stream, "{INVALID_RECIPIENT_USERNAME} You did not enter a username"){
                eprintln!("{ERROR_STAUTS} Failed to send message: {r}");
            }
        }

    if recipient.len() > 16{
        if let Err(r) = writeln!(sender_stream, "{INVALID_RECIPIENT_USERNAME} That username was too long. Max characters is 16"){
            eprintln!("{ERROR_STAUTS} Failed to send message: {r}");
        }
    }

    if !is_valid_username(recipient){
        if let Err(r) = writeln!(sender_stream, "{INVALID_RECIPIENT_USERNAME} That username  contains an invalid charecter. Make sure it only contains characters a-z, A-Z and/or 0-9"){
            eprintln!("{ERROR_STAUTS} Failed to send message: {r}");
        }
    }
}//end of private_message function

fn is_valid_message(message: &str) -> bool {
    !message.trim().is_empty()
}