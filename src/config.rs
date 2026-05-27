use clap::Parser;

#[derive(Parser, Debug)]
pub(crate) struct AppConfig {
    #[clap(long,default_value="0.0.0.0",env="APP_HOST")]
    pub(crate) host: String,
    #[clap(long,default_value="1000",env="APP_PORT")]
    pub(crate) port: u16,
}