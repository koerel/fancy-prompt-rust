mod modules;
mod config;
mod utils;
use futures::future::join_all;

#[tokio::main]
async fn main() {
    let config = config::load();
    let commands = config.modules.iter().map(|module| module.name.clone()).collect::<Vec<_>>();
    let tasks = commands.iter().map(|command| modules::run(command, &config)).collect::<Vec<_>>();
    let results = join_all(tasks).await;
    let output = results.join("");
    println!("{}", output);
}
