// use std::process::Command;
use std::{io , fs};

pub fn folder()
{
    let mut path: String = String::new();

    println!("enter directory path : ");
    io::stdin().read_line(&mut path).expect("failed to get path");

    let path = path.trim();

    if path.is_empty()
    {
        println!("directory path cant be empty");
        return;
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

    let res = fs::create_dir_all(path);

    match res {
        Err(err) =>
        {
            println!("failed to create directory!!");
            println!("{}" , err);
        }
        Ok(_) =>
        {
            println!("directory created");
        }
    }
}