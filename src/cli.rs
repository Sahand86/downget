use clap::{Arg, ArgAction, Command};
pub fn build_cli() -> Command {
    Command::new("downget")
        .about("downget is a simple download manager!")
        .version(env!("CARGO_PKG_VERSION"))
        .arg_required_else_help(true)
        .subcommand_required(true)
        .subcommand(
            Command::new("start")
                .about("Start downloading files from the provided URLs")
                .arg(
                    Arg::new("urls")
                        .help("The \"URL(s)\" to download from")
                        .value_name("URL(s)")
                        .required(true)
                        .num_args(1..),
                )
                .arg(
                    Arg::new("output_files")
                        .help("The \"output file(s)(paths)\" to write on")
                        .value_name("OUTPUT FILE(s)")
                        .short('o')
                        .long("output")
                        .required(false)
                        .num_args(1..),
                )
                .arg(
                    Arg::new("proxy")
                        .short('x')
                        .long("proxy")
                        .value_name("PROXY_URL")
                        .help("Proxy URL, e.g. socks5h://127.0.0.1:9050"),
                )
                .arg(
                    Arg::new("silent")
                        .help("silent mode for scripts")
                        .short('s')
                        .long("silent")
                        .action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("user")
                        .help("Basic HTTP authentication, e.g, admin:1234 (user:pass)")
                        .long("user")
                        .short('u')
                        .value_name("USER:PASSWORD"),
                )
                .arg(
                    Arg::new("token")
                        .help("Bearer token for http authentication")
                        .long("token")
                        .short('t')
                        .value_name("TOKEN"),
                )
                .arg(
                    Arg::new("max_speed")
                        .help("Limit download speed (e.g, 500K, 1M)")
                        .long("limit")
                        .short('l')
                        .value_name("SPEED"),
                )
                .arg(
                    Arg::new("sha256")
                        .help("Expected SHA-256 hash to verify file integrity")
                        .long("sha256")
                        .value_name("HASH"),
                )
                .arg(
                    Arg::new("delete_on_fail")
                        .help("Delete the downloaded file if the checksum verification failed")
                        .long("delete-on-fail")
                        .action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("schedule")
                        .help("Schedule download at a specific time (format: YYYY-MM-DD HH:MM:SS)")
                        .long("at")
                        .value_name("DATETIME"),
                ),
        )
}
