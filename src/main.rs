use clap::{App, Arg};
use regex::Regex;
use std::fs::File;
use std::io::{BufRead, BufReader};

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
        .arg(
            Arg::with_name("file")
                .help("path of the file to search from")
                .takes_value(true)
                .required(true),
        )
        .get_matches();

    let pattern = args.value_of("pattern").unwrap();
    let re = Regex::new(pattern).unwrap();

    let filepath = args.value_of("file").unwrap();
    let fd = File::open(filepath).unwrap();

    let file_reader = BufReader::new(fd);

    for (index, line) in file_reader.lines().enumerate() {
        let ln = line.unwrap();

        match re.find(&ln) {
            Some(_) => println!("{} {}", index + 1, &ln),
            None => (),
        };
    }
}
