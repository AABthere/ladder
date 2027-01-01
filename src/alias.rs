use crate::help;
use std::fs::OpenOptions;
use std::io::Write;
use std::env;
use std::io;
use std::path::Path;
// use std::process::Command;

fn get_name() -> String
{
    let mut get: String = String::new();

    println!("enter shortcut name : ");

    io::stdin().read_line(&mut get).unwrap();

    get.trim().to_string()
}

fn path() -> Option<String>
{
    let mut get: String = String::new();

    println!("enter project path : ");

    io::stdin().read_line(&mut get).unwrap();

    let path = get.trim();

    if path.is_empty()
    {
        println!("directory path cant be empty");
        return Option::None;
    }

    let home = std::env::var("HOME").expect("cant find home directory");

    let path = if path == "~" {home.clone()}
    else if let Some(rest) = path.strip_prefix("~/")
    {
        format!("{home}/{rest}")
    }
    else 
    {
        path.to_string()
    };

    let p = Path::new(&path);

    if !p.exists()
    {
        println!("this path dosent exists");
        return None;
    }
    
    if !p.is_dir()
    {
        println!("this path isnt a directory");
        return None;
    }

    Some(path)
}

fn get_path() -> String
{
    loop {
        let p: Option<String> = path();

        match p {
            None => {continue;}

            Some(v) => {break v;}
        }
    }
}

fn get_commands() -> Vec<String>
{
    let mut commands: Vec<String> = Vec::new();

    loop {
        let mut get: String = String::new();

        println!("enter additional command (empty for none) : ");
        io::stdin().read_line(&mut get).unwrap();

        let cm = get.trim();

        if cm.is_empty()
        {
            break;
        }
        else {
            commands.push(cm.to_string());
            continue;
        }
    }

    commands
}

fn proj() -> String
{
    let name: String = get_name();

    let path: String = get_path();

    let commands: Vec<String> = get_commands();

    let mut func: String = String::new();

    func.push_str("\n");
    func.push_str(&name);
    func.push_str("(){\n");
    func.push_str("\tcd \"");
    func.push_str(&path);
    func.push_str("\" && pwd && ls\n");

    for cm in commands {
        func.push_str("\t");
        func.push_str(&cm);
        func.push_str(";\n");
    }

    func.push_str("}\n");

    func
}

fn shell() -> Option<String>
{
    let sh =  env::var("SHELL");

    match sh {
        Ok(v) =>
        {
            match v.rsplit("/").next(){
                None =>
                {
                    Option::None
                }   

                Some(shel) =>
                {
                    let h: Result<String, env::VarError> = env::var("HOME");

                    match h {
                        Ok(val) =>
                        {
                            match shel {
                                "bash" =>
                                {
                                    Option::Some(format!("{val}/.bashrc"))
                                }

                                "zsh" =>
                                {
                                    Option::Some(format!("{val}/.zshrc"))
                                }

                                "fish" =>
                                {
                                    Option::None
                                }

                                _ => 
                                {
                                    Option::None
                                }
                            }
                        }

                        Err(_) =>
                        {
                            Option::None
                        }
                    }
                }    
            }
        }

        Err(_) =>
        {
            Option::None
        }
    }
}

fn append(p: String)
{
    let shell = shell();

    match shell {
        None =>
        {
            println!("cannot find your shell")
        }

        Some(v) =>
        {
            let file = OpenOptions::new().append(true).create(false).open(v);

            match file {
                Err(e) =>
                {
                    println!("cannot access to your shell!");
                    println!("{e}")
                }

                Ok(mut val) =>
                {
                    let res = val.write_all(p.as_bytes());

                    match res {
                        Ok(_) =>
                        {
                            println!("your function is ready to use")
                        }

                        Err(e) =>
                        {
                            println!("cannot edit your shell config!\n{e}")
                        }
                    }
                }
            }
        }
    }
}

pub fn main(pattern: &str)
{
    match pattern {
        "project" =>
        {
            append(proj());
        }

        _ => {help::invalid();}
    }
}