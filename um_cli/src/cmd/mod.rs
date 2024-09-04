use clap::Subcommand;

pub mod qmc1;

#[derive(Subcommand)]
pub enum Commands {
    #[command(name = "qmc1")]
    QMCv1(qmc1::ArgsQMCv1),
}
