use std::process::Command;
use std::io;

#[derive(PartialEq)]
pub enum Stat
{
    Failed,
    Successed,
    Invalid
}

const RED: &str = "\x1b[31m";
const GREEN: &str = "\x1b[32m";
const CYAN: &str = "\x1b[36m";
const RESET: &str = "\x1b[0m";

fn key_writer(k: &str, f: &str)
{
    println!("\t{CYAN}[{k}]{RESET} {GREEN}[{f}]{RESET}")
}

pub fn menu()
{
    println!("\nusing ladder git is easy!\n");
    println!("{CYAN}[key]{RESET} {GREEN}[action]{RESET}\n");
    println!("just write ladder git key1 key2 key3 key4 and ladder will do them one by one\n");
    println!("you can also write them like this key1key2key3key4 and there is no diffrence between this two methods\n");

    key_writer("a", "add");
    key_writer("c", "commit");
    key_writer("p", "pull");
    key_writer("P", "push");
    key_writer("s", "stat");
    key_writer("t", "tag");
    key_writer("C", "clone");
    key_writer("h", "history");
    key_writer("i", "init");
    key_writer("r", "restore");
    key_writer("f", "fetch");
}

// runs a git command
fn run_git(args: &[&str], action: &str) -> Stat
{

    let res = Command::new("git").args(args).status();

    match res {
        Ok(s) =>
        {
            if s.success()
            {
                println!("\r\n{GREEN}{action} completed successfully!{RESET}");
                Stat::Successed
            }
            else
            {
                println!("\r\n{RED}{action} failed with exit status: {RESET}{s}");
                Stat::Failed
            }
        }
        Err(e) =>
        {
            println!("\r\n{RED}{action} failed: {RESET}{e}");
            Stat::Failed
        }
    }
}

fn get_input(message: &str) -> String
{

    let mut input = String::new();

    println!("{CYAN}{message}{RESET}");
    io::stdin().read_line(&mut input).unwrap();

    input.trim().to_string()
}

pub fn pull() -> Stat
{
    run_git(&["pull"], "Pull")
}

pub fn push() -> Stat
{
    run_git(&["push"], "Push")
}

pub fn commit() -> Stat
{
    let msg = get_input("enter message for commit:");

    if msg.is_empty()
    {
        println!("{RED}commit message cannot be empty!{RESET}");
        return Stat::Failed;
    }

    run_git(&["commit", "-m", &msg], "Commit")
}

pub fn add() -> Stat
{
    run_git(&["add", "."], "Add")
}

pub fn restore() -> Stat
{
    let path = get_input("enter file or directory to restore:");

    if path.is_empty()
    {
        println!("{RED}path cannot be empty!{RESET}");
        return Stat::Failed;
    }

    run_git(&["restore", "--", &path], "Restore")
}

pub fn tag() -> Stat
{
    let name = get_input("enter tag name:");

    if name.is_empty()
    {
        println!("{RED}tag name cannot be empty!{RESET}");
        return Stat::Failed;
    }

    run_git(&["tag", &name], "Tag")
}

pub fn status() -> Stat
{
    run_git(&["status"], "Status")
}

pub fn history() -> Stat
{
    run_git(&["log", "--oneline"], "History")
}

// pub fn branches()
// {
//     run_git(&["branch"], "Branches");
// }

// pub fn new_branch()
// {
//     let name = get_input("enter new branch name:");

//     if name.is_empty()
//     {
//         println!("{RED}branch name cannot be empty!{RESET}");
//         return;
//     }

//     run_git(&["branch", &name], "Create branch");
// }

// pub fn switch()
// {
//     let name = get_input("enter branch name:");

//     if name.is_empty()
//     {
//         println!("{RED}branch name cannot be empty!{RESET}");
//         return;
//     }

//     run_git(&["switch", &name], "Switch branch");
// }

pub fn fetch() -> Stat
{
    run_git(&["fetch"], "Fetch")
}

// pub fn remotes()
// {
//     run_git(&["remote", "-v"], "Remotes");
// }

// pub fn differences()
// {
//     run_git(&["diff"], "Differences");
// }

pub fn init() -> Stat
{
    run_git(&["init"], "Initialize repository")
}

pub fn clone() -> Stat
{
    let url = get_input("enter repository URL:");

    if url.is_empty()
    {
        println!("{RED}repository URL cannot be empty!{RESET}");
        return Stat::Failed;
    }

    run_git(&["clone", &url], "Clone")
}

pub fn main(ar: &str) -> Stat
{
    match ar {
        "a" => {add()}
        "c" => {commit()}
        "p" => {pull()}
        "P" => {push()}
        "t" => {tag()}
        "s" => {status()}
        "h" => {history()}
        "C" => {clone()}
        "i" => {init()}
        "r" => {restore()}
        "f" => {fetch()}
        _ =>
        {
            Stat::Invalid
        }
    }
}