use std::{env, sync::LazyLock};
use git::Stat;
mod distro;
mod help;
mod pack;
mod git;
mod new;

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

pub static DISTRO: LazyLock<Distro> = LazyLock::new(|| {
    distro::detect()
});

fn main() 
{
    let args: Vec<String> = env::args().skip(1).collect();
    

    // println!("{}" , args.len());
    if args.len() < 1
    {
        help::main();
    }
    else {
        match args[0].as_str() {
        "help" => {help::main();}
        "update" => 
        {
            if args.len() == 1
            {
                pack::update()
            }
            else
            {
                for ar in args.iter().skip(1)
                {
                    pack::update_package(&ar);
                }
            }
        }
        "install" =>
        {
            if args.len() == 1
            {
                help::invalid();
            }
            else 
            {
                for ar in args.iter().skip(1)
                {
                    pack::install(&ar);
                }
            }
        }
        "git" => {
            if args.len() == 1
            {
                git::menu();
            }
            else
            {
                'commands: for ar in args.iter().skip(1)
                {
                    let s: Stat = git::main(ar);

                    match s {
                        Stat::Failed => {
                            println!("failed to do {ar}!");
                            break;
                        }

                        Stat::Successed => {println!("{ar} successed!")}

                        Stat::Invalid =>
                        {
                            for c in ar.chars(){
                                let x = c.to_string();

                                let stat: Stat = git::main(&x);

                                match stat {
                                    Stat::Failed => {
                                        println!("failed to do {x}!");
                                        break 'commands;
                                    }

                                    Stat::Successed => {println!("{x} successed!")}

                                    Stat::Invalid => {
                                        println!("{x} not found in git commands")
                                        ;git::menu()
                                        ;break 'commands;
                                    }
                                }
                            }
                        }
                    }
                }    
            }
        }
        "new" =>
        {
            if args.len() == 1 {help::invalid();}
            else if args.len() == 2
            {
                match args[1].as_str() {
                    "folder" => {new::folder();}
                    _ => {help::invalid();}
                }    
            }
            else {help::invalid();}
        }
        _ => {help::invalid();}
    }
    }
}
