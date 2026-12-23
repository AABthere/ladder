const RED: &str = "\x1b[31m";
// const GREEN: &str = "\x1b[32m";
const CYAN: &str = "\x1b[36m";
// const YELLOW: &str = "\x1b[33m";
// const MAGENTA: &str = "\x1b[35m";
const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";

pub fn main()
{
    println!("{BOLD}{CYAN}Ladder{RESET}");
    println!("\twelcome to Ladder");
    println!("{BOLD}{CYAN}Commands{RESET}");
    println!("\thelp\tDisplay help");
    println!("\tupdate\tUpdate package\tyou can leave package empty for updating system");
    println!("\tgit\tlazy git commands")
}

pub fn invalid()
{
    println!("{BOLD}{RED}Invalid input{RESET}\n");
    println!("{BOLD}{CYAN}Commands{RESET}");
    println!("\thelp\tDisplay help");
    println!("\tupdate\tupdate package\tyou can leave package empty for updating system");
    println!("\tgit\tlazy git commands")
}