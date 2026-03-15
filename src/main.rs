use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::process;

fn main() {
    // Collect command-line arguments
    let args: Vec<String> = env::args().collect();

    // 1. Determine the input source (File or Stdin)
    let reader: Box<dyn BufRead> = if args.len() > 1 {
        let filename = &args[1];
        match File::open(filename) {
            Ok(file) => Box::new(BufReader::new(file)),
            Err(e) => {
                eprintln!("sort: cannot read {}: {}", filename, e);
                process::exit(1);
            }
        }
    } else {
        // Fallback to stdin if no file is provided
        Box::new(BufReader::new(io::stdin()))
    };

    // 2. Read all lines into a Vector
    let mut lines: Vec<String> = Vec::new();
    for line_result in reader.lines() {
        match line_result {
            Ok(line) => lines.push(line),
            Err(e) => {
                eprintln!("sort: error reading input: {}", e);
                process::exit(1);
            }
        }
    }

    // 3. Sort the lines
    // Rust's standard sort uses pattern-defeating quicksort (pdqsort), 
    // which is highly optimized and fast.
    lines.sort();

    // 4. Print the sorted output
    for line in lines {
        println!("{}", line);
    }
}