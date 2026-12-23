
use crate::{DISTRO, Distro};
use std::process::Command;

const RED: &str = "\x1b[31m";
const CYAN: &str = "\x1b[36m";
const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";


fn ex(pr: &str, args: &[&str])
{
    match Command::new(pr).args(args).status()
    {
        Ok(status) =>
        {
            if status.success()
            {
                println!("{CYAN}done!{RESET}");
            }
            else
            {
                println!("{BOLD}{RED}command failed{RESET} :\n {status}");
            }
        }

        Err(e) =>
        {
            println!("{BOLD}{RED}failed to execute command{RESET} :\n {e}");
        }
    }
}


pub fn install(p: &str)
{
    match *DISTRO
    {
        Distro::Arch =>
        {
            ex("sudo", &["pacman", "-S", "--needed", p]);
        }

        Distro::Omarchy =>
        {
            ex("sudo", &["pacman", "-S", "--needed", p]);
        }

        Distro::Debian =>
        {
            ex("sudo", &["apt", "install", p]);
        }

        Distro::Fedora =>
        {
            ex("sudo", &["dnf", "install", p]);
        }

        Distro::SUSE =>
        {
            ex("sudo", &["zypper", "install", p]);
        }

        Distro::Alpine =>
        {
            ex("sudo", &["apk", "add", p]);
        }

        Distro::Void =>
        {
            ex("sudo", &["xbps-install", p]);
        }

        Distro::Gentoo =>
        {
            ex("sudo", &["emerge", p]);
        }

        Distro::Nix =>
        {
            println!("{BOLD}{RED}Nix uses package attributes, not ordinary package names.{RESET}");
            println!("Package requested: {p}");
        }

        Distro::Slackware =>
        {
            println!("{BOLD}{RED}Slackware package installation is not implemented yet.{RESET}");
            println!("Package requested: {p}");
        }

        Distro::Unknown =>
        {
            println!("{BOLD}{RED}unsupported distribution{RESET}!");
        }
    }
}

pub fn update_package(p: &str)
{
    match *DISTRO
    {
        Distro::Arch =>
        {
            ex("sudo", &["pacman", "-S", "--needed", p]);
        }

        Distro::Omarchy =>
        {
            ex("sudo", &["pacman", "-S", "--needed", p]);
        }

        Distro::Debian =>
        {
            ex("sudo", &["apt", "update"]);
            ex("sudo", &["apt", "install", "--only-upgrade", p]);
        }

        Distro::Fedora =>
        {
            ex("sudo", &["dnf", "upgrade", "--refresh", p]);
        }

        Distro::SUSE =>
        {
            ex("sudo", &["zypper", "update", p]);
        }

        Distro::Alpine =>
        {
            ex("sudo", &["apk", "update"]);
            ex("sudo", &["apk", "upgrade", p]);
        }

        Distro::Void =>
        {
            ex("sudo", &["xbps-install", "-S", "-u", p]);
        }

        Distro::Gentoo =>
        {
            ex("sudo", &["emerge", "--update", p]);
        }

        Distro::Nix =>
        {
            println!("{RED}{BOLD}Package-specific updates require Nix profile or configuration handling.{RESET}");
        }

        Distro::Slackware =>
        {
            println!("{RED}{BOLD}Package-specific updates are not implemented yet.{RESET}");
        }

        Distro::Unknown =>
        {
            println!("{RED}{BOLD}unsupported Linux distribution!{RESET}");
        }
    }
}

pub fn update()
{
    match *DISTRO
    {
        Distro::Arch =>
        {
            ex("sudo", &["pacman", "-Syu"]);
        }

        Distro::Omarchy =>
        {
            ex("omarchy", &["update"]);
        }

        Distro::Debian =>
        {
            ex("sudo", &["apt", "update"]);
            ex("sudo", &["apt", "upgrade"]);
        }

        Distro::Fedora =>
        {
            ex("sudo", &["dnf", "upgrade", "--refresh"]);
        }

        Distro::SUSE =>
        {
            ex("sudo", &["zypper", "refresh"]);
            ex("sudo", &["zypper", "update"]);
        }

        Distro::Alpine =>
        {
            ex("sudo", &["apk", "update"]);
            ex("sudo", &["apk", "upgrade"]);
        }

        Distro::Void =>
        {
            ex("sudo", &["xbps-install", "-Su"]);
        }

        Distro::Gentoo =>
        {
            ex("sudo", &["emerge", "--sync"]);
            ex("sudo", &["emerge", "--ask", "--update", "--deep", "--newuse", "@world"]);
        }

        Distro::Nix =>
        {
            ex("sudo", &["nixos-rebuild", "switch", "--upgrade"]);
        }

        Distro::Slackware =>
        {
            ex("sudo", &["slackpkg", "update"]);
            ex("sudo", &["slackpkg", "upgrade-all"]);
        }

        Distro::Unknown =>
        {
            println!("{RED}{BOLD}unsupported Linux distribution!{RESET}");
        }
    }
}
