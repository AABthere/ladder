mod distro;
mod help;
mod pack;
mod git;
mod new;
mod cli;

use std::{sync::LazyLock};
use crate::distro::Distro;

pub static DISTRO: LazyLock<Distro> = LazyLock::new(|| {
    distro::detect()
});

fn main() 
{
    cli::run();
}