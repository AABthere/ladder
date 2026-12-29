use std::{fs, io};

pub enum Distro {
    Arch,
    Debian,
    Fedora,
    SUSE,
    Alpine,
    Void,
    Gentoo,
    Nix,
    Slackware,
    Omarchy,
    Unknown,
}

const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";
const GREEN: &str = "\x1b[32m";
const MAGENTA: &str = "\x1b[35m";
const CYAN: &str = "\x1b[36m";
const RED: &str = "\x1b[31m";

fn get_distro() -> Distro
{
    println!("{BOLD}{GREEN}which one is your linux distro ?{RESET}");

    loop {
        println!("\n{RED}pick it from the menu{RESET}");

        println!("\t{MAGENTA}[1]{RESET} {CYAN}Arch{RESET}");
        println!("\t{MAGENTA}[2]{RESET} {CYAN}Debian{RESET}");
        println!("\t{MAGENTA}[3]{RESET} {CYAN}Fedora{RESET}");
        println!("\t{MAGENTA}[4]{RESET} {CYAN}SUSE{RESET}");
        println!("\t{MAGENTA}[5]{RESET} {CYAN}Alpine{RESET}");
        println!("\t{MAGENTA}[6]{RESET} {CYAN}Void{RESET}");
        println!("\t{MAGENTA}[7]{RESET} {CYAN}Gentoo{RESET}");
        println!("\t{MAGENTA}[8]{RESET} {CYAN}Nix{RESET}");
        println!("\t{MAGENTA}[9]{RESET} {CYAN}Slackware{RESET}");
        println!("\t{MAGENTA}[10]{RESET} {CYAN}Unknown{RESET}");

        let mut get: String = String::new();

        io::stdin().read_line(&mut get).expect("failed to get your distro!!");

        match get.trim().parse::<u8>() {
            Ok(v) =>
            {
                match v {
                    1 => { break Distro::Arch; }
                    2 => { break Distro::Debian; }
                    3 => { break Distro::Fedora; }
                    4 => { break Distro::SUSE; }
                    5 => { break Distro::Alpine; }
                    6 => { break Distro::Void; }
                    7 => { break Distro::Gentoo; }
                    8 => { break Distro::Nix; }
                    9 => { break Distro::Slackware; }
                    10 => { break Distro::Unknown; }

                    _ =>
                    {
                        println!("{BOLD}{RED}enter valid option{RESET}");
                        continue;
                    }
                }
            }

            Err(e) =>
            {
                println!("{BOLD}{RED}{e}{RESET}");
                continue;
            }
        }
    }
}

fn distro_from_id(id: &str) -> Distro
{
    match id.trim().trim_matches('"').trim_matches('\'') {
        "arch" | "manjaro" => Distro::Arch,

        "omarchy" => Distro::Omarchy,

        "debian" | "ubuntu" | "linuxmint" => Distro::Debian,

        "fedora" | "rhel" | "centos" | "rocky" | "almalinux" => Distro::Fedora,

        "opensuse" | "opensuse-tumbleweed" | "opensuse-leap" | "suse" => Distro::SUSE,

        "alpine" => Distro::Alpine,

        "void" => Distro::Void,

        "gentoo" => Distro::Gentoo,

        "nix" | "nixos" => Distro::Nix,

        "slackware" => Distro::Slackware,

        _ => Distro::Unknown,
    }
}

pub fn detect() -> Distro
{
    let release = match fs::read_to_string("/etc/os-release") {
        Ok(v) =>
        {
            v
        }

        Err(e) =>
        {
            println!("{e}");
            String::new()
        }
    };

    let mut id = String::new();
    let mut id_like = String::new();

    for line in release.lines()
    {
        if let Some(v) = line.strip_prefix("ID=")
        {
            id = v.trim().trim_matches('"').trim_matches('\'').to_string();
        }

        if let Some(v) = line.strip_prefix("ID_LIKE=")
        {
            id_like = v.trim().trim_matches('"').trim_matches('\'').to_string();
        }
    }

    let mut linux_distro: Distro = distro_from_id(&id);

    if matches!(linux_distro, Distro::Unknown)
    {
        for distro in id_like.split_whitespace()
        {
            linux_distro = distro_from_id(distro);

            if !matches!(linux_distro, Distro::Unknown)
            {
                break;
            }
        }
    }

    if matches!(linux_distro, Distro::Unknown)
    {
        linux_distro = get_distro();
    }

    linux_distro
}
