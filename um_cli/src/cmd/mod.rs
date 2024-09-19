use clap::Subcommand;

pub mod joox;
pub mod kgm;
pub mod ncm;
pub mod qmc1;
pub mod qmc2;
pub mod qtfm;
pub mod xiami;
pub mod xmly;

#[derive(Subcommand)]
pub enum Commands {
    #[command(name = "qmc1")]
    QMCv1(qmc1::ArgsQMCv1),
    #[command(name = "qmc2")]
    QMCv2(qmc2::ArgsQMCv2),
    #[command(name = "ncm")]
    NCM(ncm::ArgsNCM),
    #[command(name = "kgm")]
    KGM(kgm::ArgsKGM),
    #[command(name = "joox")]
    JOOX(joox::ArgsJoox),
    #[command(name = "xmly")]
    XMLY(xmly::ArgsXimalaya),
    #[command(name = "xiami")]
    Xiami(xiami::ArgsXiami),
    #[command(name = "qtfm")]
    QTFM(qtfm::ArgsQingTingFM),
}
