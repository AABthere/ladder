use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode},
    terminal::{enable_raw_mode, disable_raw_mode, Clear, ClearType},
    execute,
};

use std::process::Command;

use std::io;

const RED: &str = "\x1b[31m";
const GREEN: &str = "\x1b[32m";
const CYAN: &str = "\x1b[36m";
// const YELLOW: &str = "\x1b[33m";
// const MAGENTA: &str = "\x1b[35m";
// const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";

fn key_writer(k: &str , f: &str , k2: &str , f2: &str)
{
    println!("\t{CYAN}[{k}]{RESET} {GREEN}[{f}]{RESET}\t{CYAN}[{k2}]{RESET} {GREEN}[{f2}]{RESET}")
}

fn menu()
{
    println!("using ladder git is easy!");
    println!("{CYAN}[key]{RESET} {GREEN}[action]{RESET}");

    key_writer("a", "add" , "c" , "commit");
    key_writer("p", "pull" , "P" , "push");
    key_writer("R", "restore", "t", "tag");
    key_writer("s", "status" , "h" , "history");
    key_writer("b", "branches" , "n" , "new branch");
    key_writer("S", "switch" , "f" , "fetch");
    key_writer("r", "remotes" , "d" , "differences");
    key_writer("i", "init" , "x" , "clone");
    println!("\t{CYAN}[q]{RESET} {RED}[quit]{RESET}");
    println!("\n");
}

pub fn pull()
{
    disable_raw_mode().unwrap();

    let res = Command::new("git").arg("pull").status();

    enable_raw_mode().unwrap();

    match res {
        Ok(s) => 
        {
            println!("\r\n{GREEN}pulled whit exit code : {RESET}{s}");
        }
        Err(e) => 
        {
            println!("{RED}pulling failed whit status code : {RESET}{e}")
        }
    }
}

pub fn push()
{
    disable_raw_mode().unwrap();

    let res = Command::new("git").arg("push").status();

    enable_raw_mode().unwrap();

    match res {
        Ok(s) =>
        {
            println!("\r\n{GREEN}pushed whit exit code : {RESET}{s}");
        }
        Err(e) =>
        {
            println!("{RED}pushing failed whit status code : {RESET}{e}")
        }
    }
}

pub fn commit()
{
    disable_raw_mode().unwrap();
    let mut msg: String = String::new();

    println!("{CYAN}enter message for commit : {RESET}");
    io::stdin().read_line(&mut msg).unwrap();


    let res = Command::new("git").arg("commit").arg("-m").arg(msg.trim()).status();

    enable_raw_mode().unwrap();

    match res {
        Ok(s) =>
        {
            println!("\r\n{GREEN}commited whit exit code : {RESET}{s}");
        }
        Err(e) =>
        {
            println!("{RED}commiting failed whit status code : {RESET}{e}")
        }
    }
}

pub fn add()
{
    disable_raw_mode().unwrap();

    let res = Command::new("git").arg("add").arg(".").status();

    enable_raw_mode().unwrap();

    match res {
        Ok(s) =>
        {
            println!("\r\n{GREEN}added whit exit code : {RESET}{s}");
        }
        Err(e) =>
        {
            println!("{RED}adding failed whit status code : {RESET}{e}")
        }
    }
}

fn listen()
{
    loop {
        let event = event::read().unwrap();

        if let Event::Key(key) = event {
            match key.code {
                KeyCode::Char('p') => pull(),
                KeyCode::Char('P') => push(),
                KeyCode::Char('c') => commit(),
                KeyCode::Char('a') => add(),
                KeyCode::Char('q') => break,
                _ => {}
            }
        }
    }
}

pub fn main() 
{
    // Clear terminal
    execute!(
        io::stdout(),
        Clear(ClearType::All),
        MoveTo(0 , 0),
    ).unwrap();

    menu();

    enable_raw_mode().unwrap();
    listen();
    disable_raw_mode().unwrap();
}