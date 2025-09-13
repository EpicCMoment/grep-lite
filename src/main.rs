use regex::Regex;

fn main() {
    let re = Regex::new("picture").unwrap();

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
