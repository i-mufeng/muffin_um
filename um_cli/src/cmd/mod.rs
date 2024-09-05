use clap::Subcommand;

pub mod qmc1;
pub mod qmc2;

#[derive(Subcommand)]
pub enum Commands {
    #[command(name = "qmc1")]
    QMCv1(qmc1::ArgsQMCv1),
    #[command(name = "qmc2")]
    QMCv2(qmc2::ArgsQMCv2),
}
