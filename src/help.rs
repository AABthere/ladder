
const RED: &str = "\x1b[31m";
const GREEN: &str = "\x1b[32m";
const CYAN: &str = "\x1b[36m";
const YELLOW: &str = "\x1b[33m";
const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";


pub fn main()
{
    println!();
    println!("{BOLD}{CYAN}Ladder{RESET}");
    println!("\tYour Linux tasks, made easier.");
    println!();

    println!("{BOLD}{CYAN}USAGE{RESET}");
    println!("\tladder {YELLOW}<command>{RESET} {GREEN}[arguments]{RESET}");
    println!();

    println!("{BOLD}{CYAN}COMMANDS{RESET}");

    println!("\t{GREEN}help{RESET}");
    println!("\t\tDisplay this help menu.");
    println!();

    println!("\t{GREEN}install{RESET} {YELLOW}<package...>{RESET}");
    println!("\t\tInstall one or more packages.");
    println!("\t\tExample: ladder install firefox vlc");
    println!();

    println!("\t{GREEN}update{RESET} {YELLOW}[package...]{RESET}");
    println!("\t\tUpdate the entire system or selected packages.");
    println!("\t\tExample: ladder update");
    println!("\t\tExample: ladder update firefox");
    println!();

    println!("\t{GREEN}git{RESET}");
    println!("\t\tOpen the interactive Git interface.");
    println!("\t\tExample: ladder git");
    println!();

    println!("{BOLD}{CYAN}EXAMPLES{RESET}");
    println!("\tladder help");
    println!("\tladder install firefox");
    println!("\tladder update");
    println!("\tladder update firefox");
    println!("\tladder git");
    println!();

    println!("{BOLD}{CYAN}ABOUT{RESET}");
    println!("\tLadder is a Rust-powered Linux utility.");
    println!("\tIt provides a unified interface for");
    println!("\tpackage management and Git operations.");
    println!();

    println!("{CYAN}Make your way easier.{RESET}");
    println!();
}


pub fn invalid()
{
    println!();
    println!("{BOLD}{RED}Unknown command!{RESET}");
    println!("{YELLOW}Use 'ladder help' to see available commands.{RESET}");
    println!();
}
