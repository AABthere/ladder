use crate::help;
use std::fs::OpenOptions;
use std::io::Write;
use std::env;
use std::io;
use std::path::Path;
// use std::process::Command;

fn get_proj_name() -> String
{
    let mut get: String = String::new();

    println!("enter shortcut name : ");

    io::stdin().read_line(&mut get).unwrap();

    get.trim().to_string()
}

fn get_proj_path1() -> Option<String>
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

fn get_proj_path() -> String
{
    loop {
        let p: Option<String> = get_proj_path1();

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
    let name: String = get_proj_name();

    let path: String = get_proj_path();

    let commands: Vec<String> = get_commands();

    let mut func: String = String::new();

    let temp = "{";

    func.push_str(&format!("\n\n{name}(){temp}\n\tcd \"{path}\" && pwd && ls"));

    for cm in commands {
        func.push_str(&format!("\n\t{cm};"));
    }

    func.push_str("\n}");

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
                                    println!("sorry but curently fish shell is not supported!");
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

fn get_alias_name1() -> Option<String>
{
    let mut get = String::new();

    println!("enter alias shortcut : ");
    io::stdin().read_line(&mut get).unwrap();

    let name = get.trim();

    if name.is_empty()
    {
        println!("alias name cant be empty");
        return None;
    }

    if name.contains(" ")
    {
        println!("alias name cant contain space");
        return None;
    }

    Some(name.to_owned())
}

fn get_alias_name() -> String
{
    loop {
        let n = get_alias_name1();

        match n {
            None => {continue;}
            Some(v) => {break v;}
        }
    }
}

fn get_alias_commands() -> String
{
    let mut get: String = String::new();

    println!("enter command");
    io::stdin().read_line(&mut get).unwrap();

    let command = get.trim();
    command.to_owned() 
}

fn alias_generator() -> String
{
    let name = get_alias_name();

    let command = get_alias_commands();

    format!("\n\nalias {name}='{command}'")
}

fn function_name() -> String
{
    let mut get = String::new();

    println!("enter function name : ");
    io::stdin().read_line(&mut get).unwrap();

    get.trim().to_owned()    
}

fn get_func_n() -> String
{
    loop {
        let n = function_name();

        if n.is_empty()
        {
            println!("name cant be empty");
            continue;
        }

        if n.contains(" ")
        {
            println!("name cant contain space");
            continue;
        }

        break n;
    }
}

fn get_func_commands() -> Vec<String>
{
    let mut commands: Vec<String> = Vec::new();

    loop {
        let mut get = String::new(); 

        println!("enter command (empty to stop) : ");
        io::stdin().read_line(&mut get).unwrap();

        let cm = get.trim().to_owned();

        if cm.is_empty()
        {
            break;
        }
        else {
            commands.push(cm);
            continue;
        }
    };

    commands
}

fn func_generator() -> String
{
    let name = get_func_n();

    let mut commands: Vec<String> = get_func_commands();

    loop {
        if commands.len() < 1
        {
            println!("functions cant do nothing");
            commands = get_func_commands();
            continue;
        }
        else {
            break;
        }
    };

    let temp = "{";

    let mut p = format!("\n\n{name}(){temp}");

    for cm in commands
    {
        p.push_str(&format!("\n\t{cm};"));
    }

    p.push_str("\n}");

    p
}

pub fn main(pattern: &str)
{
    match pattern {
        "project" | "proj"=> {append(proj());}

        "alias" => {append(alias_generator());}

        "func" | "fn" | "function" => {append(func_generator());}

        _ => {help::invalid();}
    }
}