use std::process::Command;

pub fn earth()
{
    let s = Command::new("curl").arg("ascii.live/earth").status();

    match s 
    {
        Ok(_) =>
        {
            println!("Enjoy");
        }    

        Err(e) =>
        {
            println!("error : {e}")
        }
    }
}

pub fn parrot()
{
    let s = Command::new("curl").arg("ascii.live/parrot").status();

    match s 
    {
        Ok(_) =>
        {
            println!("Enjoy");
        }    

        Err(e) =>
        {
            println!("error : {e}")
        }
    }
}