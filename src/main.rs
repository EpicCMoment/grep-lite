fn main() {
    let search_term = "picture";

    let quote = "\
Every face, every shop, bedroom window, public-house, and
dark suare is a picture feverishly turned--in search of what?
It is the same with books.
What do we seek through millions of pages?";

    for (index, line) in quote.lines().enumerate() {
        if line.contains(search_term) {
            println!("{} {}", index + 1, line);
        }
    }
}
