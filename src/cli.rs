use crate::git::{self , Stat};
use std::env;
use crate::{help , pack , new};

pub fn run()
{
    let args: Vec<String> = env::args().skip(1).collect();
    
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
                // updates system itself
                pack::update()
            }
            else
            {
                for ar in args.iter().skip(1)
                {
                    // updates packages which user says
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
                    // installs packages for user
                    pack::install(&ar);
                }
            }
        }
        "git" => {
            if args.len() == 1
            {
                // shows git menu so user will now how to use git commands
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