use clap::{App, Arg};
use regex::Regex;

fn main() {
    let args = App::new("grep-lite")
        .version("0.1")
        .about("search for a pattern in a string")
        .arg(
            Arg::with_name("pattern")
                .help("The pattern to search for")
                .takes_value(true)
                .required(true),
        )
        .get_matches();

    let pattern = args.value_of("pattern").unwrap();
    let re = Regex::new(pattern).unwrap();

    let quote = "\
Every face, every shop, bedroom window, public-house, and
dark suare is a picture feverishly turned--in search of what?
It is the same with books.
What do we seek through millions of pages?";

    for (index, line) in quote.lines().enumerate() {
        match re.find(line) {
            Some(_) => println!("{} {}", index + 1, line),
            None => (),
        };
    }
}
