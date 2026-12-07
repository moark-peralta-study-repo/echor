use clap::{Arg, Command};

fn main() {
    let matches = Command::new("echor")
        .version("0.1.0")
        .author("Mark Lester Peralta")
        .about("Rust Echo")
        .help_template("{name} {version}\n{author}\n\n{usage-heading}\n\n{all-args}")
        .arg(
            Arg::new("text")
                .value_name("TEXT")
                .help("Input text")
                .required(true)
                .num_args(1..),
        )
        .arg(
            Arg::new("omit_newline")
                .short('n')
                .help("Do not print newline")
                .action(clap::ArgAction::SetTrue),
        )
        .get_matches();

    let text = matches
        .get_many::<String>("text")
        .unwrap()
        .map(String::as_str)
        .collect::<Vec<_>>();

    let omit_newline = matches.get_flag("omit_newline");

    // let ending = if omit_newline { "" } else { "\n" };

    // println!("Omit Newline Value: {:#?}", omit_newline);
    print!("{}{}", text.join(" "), if omit_newline { "" } else { "\n" });
    // println!("Text Value: {:#?}", text.join(" "));
    // assert_eq!(text.join(" "), "Hello world");
}
