use crate::git::{self , Stat};
use std::{env};
use crate::{help , pack , new , fun , alias};

pub fn run()
{
    let args: Vec<String> = env::args().skip(1).collect();
    
    if args.len() < 1
    {
        help::main();
    }
    else {
        match args[0].as_str() {
        "alias" => 
        {
            if args.len() == 2
            {
                alias::main(&args[1]);
            }
            else 
            {
                help::invalid();    
            }
        }
        "earth" =>
        {
            fun::earth()
        }
        "parrot" =>
        {
            fun::parrot()
        }
        "help" | "h"=> {help::main();}
        "update" | "u"=> 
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
        "install" | "i" =>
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
        "git" | "g" => {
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
        "new" | "n"=>
        {
            if args.len() == 1 {help::invalid();}
            else if args.len() == 2
            {
                match args[1].as_str() 
                {
                    "folder" | "f" => {new::folder();}
                    _ => {help::invalid();}
                }    
            }
            else {help::invalid();}
        }
        x => 
        {
            let f = x.chars().next();

            match f
            {
                None =>
                {
                    help::main();
                }

                Some(c) =>
                {
                    let rest: Vec<char> = x.chars().skip(1).collect();

                    match c.to_string().as_str() 
                    {
                        "n" =>
                        {
                            if rest.len() == 0
                            {
                                help::invalid();
                            }
                            else if rest.len() == 1 && rest[0].to_string() == "f"
                            {
                                new::folder();
                            }
                            else 
                            {
                                help::invalid();    
                            }
                        }
                        "u" =>
                        {
                            if rest.len() == 0 && args.iter().skip(1).len() == 0
                            {
                                pack::update();
                            }
                            else 
                            {
                                let mut p = String::new();

                                for pkg in rest
                                {
                                    p.push_str(&pkg.to_string());
                                }

                                pack::update_package(&p);
                            }
                        }
                        "i" =>
                        {
                            if rest.len() == 0
                            {
                                help::invalid();
                            }
                            else 
                            {
                                let mut p = String::new();

                                for pkg in rest
                                {
                                    p.push_str(&pkg.to_string());
                                }    

                                pack::install(&p);
                            }
                        }
                        "g" =>
                        {
                            if rest.len() == 0
                            {
                                git::menu();
                            }
                            else 
                            {
                                'commands: for arr in rest
                                {
                                    let ar = arr.to_string();
                                    let s: Stat = git::main(&ar);

                                    match s {
                                        Stat::Failed => {
                                            println!("failed to do {ar}!");
                                            break;
                                        }

                                        Stat::Successed => {println!("{ar} successed!")}

                                        Stat::Invalid =>
                                        {
                                            println!("{ar} not found in git  commands");
                                            git::menu();
                                            break 'commands;
                                        }
                                    }
                                }   
                            }
                        }
                    "h" => {help::main();}
                    _ => {help::invalid();}
                    }
                }
            }
        }
    }
    }
}