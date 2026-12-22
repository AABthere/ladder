use std::{env, sync::LazyLock};
mod distro;
mod help;
mod update;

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
        "update" => {
            if args.len() == 1
            {
                update::main()
            }
            else
            {
                for ar in args.iter().skip(1)
                {
                    update::package(&ar);
                }
            }
        }
        _ => {help::invalid();}
    }
    }
}
